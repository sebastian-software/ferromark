//! Rendering of many documents on background threads.
//!
//! `Renderer.toHtmlBatch` and `Renderer.toHtmlFiles` return a promise and
//! leave the JavaScript thread free while they render. Only two steps run on
//! that thread: reading the arguments, which copies every input, and making
//! the JavaScript strings of the results.
//!
//! # Threads
//!
//! The work runs on the libuv pool thread that napi-rs gives the task, plus
//! threads that live for one batch. Starting a thread costs about as much as
//! rendering a few documents, so a small batch starts none. Every thread
//! builds a renderer of its own from the options: a parsed document cannot
//! leave its thread, and transform passes may keep state.
//!
//! More threads do not always help. Rendering scales with the cores, but
//! reading files does not: on an M1 Ultra, 2,047 small files took 57 ms with
//! one thread, 23 ms with four, 21 ms with six, and 40 ms with sixteen.
//! Applications also run bundlers next to this, so four is the default limit.
//!
//! # Errors
//!
//! Threads take the documents in order and stop taking them after a failure.
//! Every document before the failed one is then done or in progress, so the
//! first failure in input order is the one reported, however the threads ran.
//! A panic counts as a failure of its document. A panic anywhere else fails
//! the batch: napi-rs does not catch panics in background work, where they
//! would end the process.

use std::num::NonZeroUsize;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use napi::bindgen_prelude::{Error, Result, Status, panic_to_error};
use napi::{Env, JsString, ScopedTask};

use crate::input::read_file;
use crate::output::js_string;
use crate::{Options, Renderer};

/// The thread limit without an explicit `concurrency`.
const DEFAULT_THREADS: usize = 4;
/// Markdown that is worth a thread of its own, in bytes.
const BYTES_PER_THREAD: usize = 64 * 1024;
/// The same for files, whose size is not known up front.
const FILES_PER_THREAD: usize = 8;

/// The documents of one batch.
pub enum Sources {
    Texts(Vec<String>),
    Files(Vec<SourceFile>),
}

/// A file to render.
pub struct SourceFile {
    /// The path the caller gave, for errors.
    name: String,
    /// The absolute path, so that a later `process.chdir()` changes nothing,
    /// or the reason why there is none.
    path: std::result::Result<PathBuf, String>,
}

/// Makes `name` absolute the way the system would when it opens the file.
fn absolute(
    directory: &std::io::Result<PathBuf>,
    name: &str,
) -> std::result::Result<PathBuf, String> {
    let path = Path::new(name);
    // An empty path names no file, not the directory.
    if path.is_absolute() || name.is_empty() {
        return Ok(path.to_owned());
    }
    let path = match directory {
        Ok(directory) => directory.join(path),
        Err(error) => return Err(format!("no working directory: {error}")),
    };
    if cfg!(windows) {
        // A path can name a drive without a root, or a root without a drive.
        std::path::absolute(path).map_err(|error| error.to_string())
    } else {
        // Nothing is normalized: `..` may follow a link, and `file/.` is an
        // error.
        Ok(path)
    }
}

impl Sources {
    /// Resolves the paths against the working directory of this moment.
    pub fn files(names: Vec<String>) -> Self {
        let directory = std::env::current_dir();
        Self::Files(
            names
                .into_iter()
                .map(|name| SourceFile {
                    path: absolute(&directory, &name),
                    name,
                })
                .collect(),
        )
    }

    fn len(&self) -> usize {
        match self {
            Self::Texts(texts) => texts.len(),
            Self::Files(files) => files.len(),
        }
    }

    /// How many threads the batch can keep busy.
    fn useful_threads(&self) -> usize {
        match self {
            Self::Texts(texts) => {
                texts.iter().map(String::len).sum::<usize>() / BYTES_PER_THREAD + 1
            }
            Self::Files(files) => files.len() / FILES_PER_THREAD + 1,
        }
        .min(self.len().max(1))
    }

    fn render(&self, index: usize, renderer: &mut Renderer) -> Result<String> {
        #[cfg(feature = "panic-test")]
        if let Self::Texts(texts) = self {
            assert_ne!(texts[index], "ferromark N-API panic-unwind verification");
        }
        let html = match self {
            Self::Texts(texts) => renderer.render_reused(&texts[index])?,
            Self::Files(files) => {
                let markdown = files[index]
                    .path
                    .as_ref()
                    .map_err(Clone::clone)
                    .and_then(|path| read_file(path))
                    .map_err(|reason| Error::new(Status::GenericFailure, reason))?;
                renderer.render_reused(&markdown)?
            }
        }
        .to_owned();
        renderer.trim_retained_buffers();
        Ok(html)
    }

    /// Names the document an error belongs to.
    fn describe(&self, index: usize, error: &Error) -> Error {
        let reason = &error.reason;
        let message = match self {
            Self::Texts(_) => format!("Document {index}: {reason}"),
            Self::Files(files) => format!("{}: {reason}", files[index].name),
        };
        Error::new(error.status, message)
    }
}

/// A batch that renders in the background and resolves to one HTML string
/// per document.
pub struct HtmlBatch {
    options: Option<Arc<Options>>,
    sources: Sources,
    threads: usize,
}

impl HtmlBatch {
    pub fn new(options: Option<Arc<Options>>, sources: Sources, concurrency: Option<u32>) -> Self {
        let limit = concurrency.map_or_else(
            || {
                thread::available_parallelism()
                    .map_or(1, NonZeroUsize::get)
                    .min(DEFAULT_THREADS)
            },
            |limit| limit.max(1) as usize,
        );
        let threads = sources.useful_threads().min(limit);
        Self {
            options,
            sources,
            threads,
        }
    }

    /// Renders every document, on this thread and its helpers, and returns the
    /// results in input order. They end with the first failure, if any.
    fn render_all(&self) -> Result<Vec<Result<String>>> {
        let queue = Queue::new(self.sources.len());
        let mut results = thread::scope(|scope| {
            // A system that refuses more threads still has this one.
            let helpers: Vec<_> = (1..self.threads)
                .map_while(|_| {
                    thread::Builder::new()
                        .name("ferromark-batch".into())
                        .spawn_scoped(scope, || self.work(&queue))
                        .ok()
                })
                .collect();
            let mut results = self.work(&queue);
            for helper in helpers {
                results.extend(helper.join().map_err(panic_to_error)?);
            }
            Ok::<_, Error>(results)
        })?;
        results.sort_unstable_by_key(|(index, _)| *index);
        results.truncate(queue.failed.into_inner().saturating_add(1));
        Ok(results.into_iter().map(|(_, result)| result).collect())
    }

    /// Renders until the documents run out or one fails, and returns what
    /// this thread rendered with the index of each document.
    fn work(&self, queue: &Queue) -> Vec<(usize, Result<String>)> {
        #[cfg(feature = "panic-test")]
        if let Sources::Texts(texts) = &self.sources {
            let marker = "ferromark N-API panic-unwind verification of a thread";
            assert!(texts.first().is_none_or(|text| text != marker), "{marker}");
        }
        let mut results = Vec::with_capacity(self.sources.len() / self.threads + 1);
        let mut renderer = None;
        while let Some(index) = queue.next() {
            let result = catch_unwind(AssertUnwindSafe(|| {
                let renderer = match &mut renderer {
                    Some(renderer) => renderer,
                    empty => empty.insert(Renderer::new(self.options.as_deref().cloned())?),
                };
                self.sources.render(index, renderer)
            }))
            .map_err(panic_to_error)
            .and_then(|result| result);
            if result.is_err() {
                queue.fail(index);
            }
            results.push((index, result));
        }
        results
    }
}

/// Hands out document indexes in order.
struct Queue {
    len: usize,
    next: AtomicUsize,
    /// The lowest index that failed, or `len`.
    failed: AtomicUsize,
}

impl Queue {
    fn new(len: usize) -> Self {
        Self {
            len,
            next: AtomicUsize::new(0),
            failed: AtomicUsize::new(len),
        }
    }

    fn next(&self) -> Option<usize> {
        let index = self.next.fetch_add(1, Ordering::Relaxed);
        (index < self.failed.load(Ordering::Relaxed).min(self.len)).then_some(index)
    }

    fn fail(&self, index: usize) {
        self.failed.fetch_min(index, Ordering::Relaxed);
    }
}

impl<'task> ScopedTask<'task> for HtmlBatch {
    type Output = Vec<Result<String>>;
    type JsValue = Vec<JsString<'task>>;

    fn compute(&mut self) -> Result<Self::Output> {
        catch_unwind(AssertUnwindSafe(|| self.render_all()))
            .map_err(panic_to_error)
            .and_then(|result| result)
    }

    // HTML can be too long for a JavaScript string, which shows only here. So
    // this takes the results in order and stops at the first failure of either
    // kind.
    fn resolve(&mut self, env: &'task Env, results: Self::Output) -> Result<Self::JsValue> {
        results
            .into_iter()
            .enumerate()
            .map(|(index, html)| {
                html.and_then(|html| js_string(env, &html))
                    .map_err(|error| self.sources.describe(index, &error))
            })
            .collect()
    }
}
