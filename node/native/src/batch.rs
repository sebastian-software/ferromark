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
//! A panic counts as a failure of its document: napi-rs does not catch panics
//! in background work, where they would end the process.

use std::num::NonZeroUsize;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use napi::bindgen_prelude::{Error, Result, Status, panic_to_error};
use napi::{Env, Task};

use crate::output::OutputText;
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
    Files(Vec<String>),
}

impl Sources {
    fn len(&self) -> usize {
        match self {
            Self::Texts(sources) | Self::Files(sources) => sources.len(),
        }
    }

    /// How many threads the batch can keep busy.
    fn useful_threads(&self) -> usize {
        match self {
            Self::Texts(texts) => {
                texts.iter().map(String::len).sum::<usize>() / BYTES_PER_THREAD + 1
            }
            Self::Files(paths) => paths.len() / FILES_PER_THREAD + 1,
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
            Self::Files(paths) => {
                let bytes = std::fs::read(&paths[index])
                    .map_err(|error| Error::new(Status::GenericFailure, error.to_string()))?;
                // Invalid UTF-8 becomes U+FFFD, as in `Buffer#toString('utf8')`.
                let markdown = String::from_utf8(bytes)
                    .unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned());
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
            Self::Files(paths) => format!("{}: {reason}", paths[index]),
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

    /// Renders until the documents run out or one fails, and returns what
    /// this thread rendered with the index of each document.
    fn work(&self, queue: &Queue) -> Vec<(usize, Result<String>)> {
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

impl Task for HtmlBatch {
    type Output = Vec<String>;
    type JsValue = Vec<OutputText>;

    fn compute(&mut self) -> Result<Self::Output> {
        let batch = &*self;
        let queue = Queue::new(batch.sources.len());
        let mut results = thread::scope(|scope| {
            // A system that refuses more threads still has this one.
            let helpers: Vec<_> = (1..batch.threads)
                .map_while(|_| {
                    thread::Builder::new()
                        .name("ferromark-batch".into())
                        .spawn_scoped(scope, || batch.work(&queue))
                        .ok()
                })
                .collect();
            let mut results = batch.work(&queue);
            for helper in helpers {
                results.extend(helper.join().map_err(panic_to_error)?);
            }
            Ok::<_, Error>(results)
        })?;
        results.sort_unstable_by_key(|(index, _)| *index);
        results
            .into_iter()
            .map(|(index, result)| result.map_err(|error| batch.sources.describe(index, &error)))
            .collect()
    }

    fn resolve(&mut self, _env: Env, html: Self::Output) -> Result<Self::JsValue> {
        Ok(html.into_iter().map(OutputText::from).collect())
    }
}
