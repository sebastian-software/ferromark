use crate::allocator::Vec;
use crate::ast::{AlignKind, Node, Span, Table, TableCell, TableRow};
use memchr::memchr;

use super::Parser;
use super::line_scan::{line_end, line_terminator_end};
use super::table_cell_source::{
    is_escaped_table_pipe, remap_table_cell_inline_spans, unescape_table_pipes,
};
use super::whitespace;
use crate::parser::error::ParseResult;

/// The first two rows of a table, as [`Parser::try_parse_table`] found them.
#[derive(Clone, Copy)]
pub(super) struct TableHead {
    header_end: usize,
    /// Start and end of the delimiter row.
    delimiter: (usize, usize),
    columns: usize,
}

impl<'a> Parser<'a> {
    /// Finds the header and delimiter rows of a GFM table in the next two
    /// lines.
    ///
    /// Table detection sits behind a cheap `|` guard in block dispatch, but it
    /// still runs on many prose lines containing pipes. Peek the first two
    /// lines directly with `memchr` and inspect slices in place instead of
    /// collecting `lines().take(2)` into a temporary `Vec`.
    pub(super) fn try_parse_table(&self) -> Option<TableHead> {
        let bytes = self.source.as_bytes();
        let p0 = self.position;
        let nl0 = line_end(bytes, p0);
        if nl0 == bytes.len() {
            return None;
        }
        // `nl0` already located the header line's terminator, so the
        // delimiter line starts one two-byte step past it.
        let p1 = self.skip_line_comments_from(line_terminator_end(bytes, nl0));
        if p1 >= bytes.len() {
            return None;
        }
        let nl1 = line_end(bytes, p1);

        let first_line = whitespace::trim(&self.source[p0..nl0]);
        memchr(b'|', first_line.as_bytes())?;

        // Second line must be the delimiter row (contains | and -)
        let second_line = whitespace::trim(&self.source[p1..nl1]);
        if memchr(b'|', second_line.as_bytes()).is_none()
            || memchr(b'-', second_line.as_bytes()).is_none()
        {
            return None;
        }

        let header_cells = Self::table_header_cells(self.options.merged_table_cells, first_line);
        (header_cells > 0 && Self::table_delimiter_cells(second_line) == Some(header_cells))
            .then_some(TableHead {
                header_end: nl0,
                delimiter: (p1, nl1),
                columns: header_cells,
            })
    }

    /// The cells a trimmed header line contributes, counting horizontal
    /// spans when merged cells are on.
    pub(super) fn table_header_cells(merged_table_cells: bool, line: &'a str) -> usize {
        if merged_table_cells {
            Self::table_row_cells_with_spans(line)
                .map(|(_, span)| span)
                .sum()
        } else {
            Self::table_row_cells(line).count()
        }
    }

    /// The cell count of a trimmed delimiter row, or `None` when a cell is
    /// not a delimiter cell.
    pub(super) fn table_delimiter_cells(line: &'a str) -> Option<usize> {
        let mut cells = 0;
        for cell in Self::table_row_cells(line) {
            delimiter_alignment(cell)?;
            cells += 1;
        }
        Some(cells)
    }

    pub(super) fn parse_table(
        &mut self,
        start: usize,
        head: TableHead,
    ) -> ParseResult<Option<Node<'a>>> {
        let header_start = self.position;
        let header_line = &self.source[header_start..head.header_end];
        let (delimiter_start, delimiter_end) = head.delimiter;
        self.position = line_terminator_end(self.source.as_bytes(), delimiter_end);

        // The delimiter row holds the alignment of every column.
        let column_count = head.columns;
        let mut align: Vec<'a, AlignKind> = self.allocator.new_vec_with_capacity(column_count);
        for cell in Self::table_row_cells(&self.source[delimiter_start..delimiter_end]) {
            if let Some(alignment) = delimiter_alignment(cell) {
                align.push(alignment);
            }
        }
        debug_assert_eq!(align.len(), column_count);

        // Build the table AST directly instead of first collecting row slices
        // into short-lived heap Vecs. Each consumed source line is parsed into
        // arena-backed cells immediately, which keeps the table path linear in
        // the input and avoids throwaway row containers.
        let mut children: Vec<'a, TableRow<'a>> = self.allocator.new_vec();
        children.push(self.parse_table_row(
            header_line,
            header_start,
            column_count,
            self.options.merged_table_cells,
        )?);

        // Parse body rows
        let mut immediate_attributes = None;
        loop {
            self.position = self.skip_line_comments_from(self.position);
            if self.is_at_end() {
                break;
            }

            if self.options.table_attributes
                && let Some(probed) = self.probe_table_attributes_line(self.position)
            {
                immediate_attributes = Some(probed);
                break;
            }

            // A blank line or another block-level construct terminates the
            // table. Ordinary lines remain data rows even without a pipe.
            let Some(trimmed_start) = self.first_non_whitespace_in_line(self.position) else {
                break;
            };
            if self
                .probe_line_without_table(self.position, trimmed_start)
                .starts_block
            {
                break;
            }

            let row_start = self.position;
            let row_line = self.consume_line();
            children.push(self.parse_table_row(
                row_line,
                row_start,
                column_count,
                self.options.merged_table_cells,
            )?);
        }

        let attributes = self.parse_table_attributes(immediate_attributes)?;
        let span = Span::new(start as u32, self.position as u32);
        Ok(Some(Node::Table(self.allocator.boxed(Table {
            align,
            children,
            attributes,
            span,
        }))))
    }

    /// Parses a table row into arena-backed AST cells without temporary heap
    /// collection.
    ///
    /// The row iterator yields borrowed cell slices from the original line.
    /// Inline parsing then writes cell children into the parser arena, so no
    /// intermediate `Vec<&str>` or owned cell text is needed.
    pub(super) fn parse_table_row(
        &self,
        line: &'a str,
        line_start: usize,
        column_count: usize,
        merged: bool,
    ) -> ParseResult<TableRow<'a>> {
        // Every row is truncated or padded to the delimiter's exact width.
        // Reserve it before parsing inline children: those arena allocations
        // otherwise prevent the cell vector from growing in place, leaving
        // each discarded backing buffer live until the arena is dropped.
        let mut cells: Vec<'a, TableCell<'a>> = self.allocator.new_vec_with_capacity(column_count);
        let line_end = line_start + line.len();
        // Most rows hold no autolink, and one look at the row is cheaper than
        // one at every cell.
        let may_autolink = self.may_hold_autolink(line);
        let mut logical_columns = 0;
        if merged {
            for (cell, requested_span) in Self::table_row_cells_with_spans(line) {
                if logical_columns >= column_count {
                    break;
                }
                let colspan = requested_span.min(column_count - logical_columns);
                cells.push(self.parse_table_cell(&cell, line_start, colspan, may_autolink)?);
                logical_columns += colspan;
            }
        } else {
            for cell in Self::table_row_cells_with_offsets(line).take(column_count) {
                cells.push(self.parse_table_cell(&cell, line_start, 1, may_autolink)?);
                logical_columns += 1;
            }
        }
        while logical_columns < column_count {
            cells.push(TableCell {
                children: self.allocator.new_vec(),
                span: Span::new(line_end as u32, line_end as u32),
                colspan: 1,
            });
            logical_columns += 1;
        }
        Ok(TableRow {
            children: cells,
            span: Span::new(line_start as u32, line_end as u32),
        })
    }

    fn parse_table_cell(
        &self,
        cell: &RowCell<'a>,
        line_start: usize,
        colspan: usize,
        may_autolink: bool,
    ) -> ParseResult<TableCell<'a>> {
        let source_start = line_start + cell.start;
        let parse = |content, offset| {
            if may_autolink {
                self.parse_inline_block(content, offset)
            } else {
                self.parse_inline_block_without_autolinks(content, offset)
            }
        };
        let children = if cell.has_escaped_pipe {
            let (content, source_map) = unescape_table_pipes(self.allocator, cell.content);
            let mut children = parse(content, 0)?;
            for child in &mut children {
                remap_table_cell_inline_spans(child, source_start as u32, &source_map);
            }
            children
        } else {
            parse(cell.content, source_start)?
        };
        Ok(TableCell {
            children,
            span: Span::new(
                source_start as u32,
                (source_start + cell.content.len()) as u32,
            ),
            colspan,
        })
    }

    /// Iterates table row cells from a line.
    ///
    /// Leading/trailing pipes are syntax delimiters, not empty cells in this
    /// parser's table model, so they are stripped once before splitting.
    pub(super) fn table_row_cells(line: &'a str) -> impl Iterator<Item = &'a str> {
        Self::table_row_cells_with_offsets(line).map(|cell| cell.content)
    }

    fn table_row_cells_with_offsets(line: &'a str) -> impl Iterator<Item = RowCell<'a>> {
        let (trimmed, trimmed_start) = whitespace::trim_with_leading(line);
        let mut content_start = trimmed_start;
        let mut content_end = trimmed_start + trimmed.len();
        if line[content_start..content_end].starts_with('|') {
            content_start += 1;
        }
        if content_start < content_end
            && line[content_start..content_end].ends_with('|')
            && !is_escaped_table_pipe(
                &line.as_bytes()[content_start..content_end],
                content_end - content_start - 1,
            )
        {
            content_end -= 1;
        }
        let content = &line[content_start..content_end];
        let bytes = content.as_bytes();
        let mut cell_start = 0;

        std::iter::from_fn(move || {
            if cell_start > bytes.len() {
                return None;
            }

            let mut search_start = cell_start;
            let mut has_escaped_pipe = false;
            while let Some(relative) = memchr(b'|', &bytes[search_start..]) {
                let pipe = search_start + relative;
                if !is_escaped_table_pipe(bytes, pipe) {
                    let raw = &content[cell_start..pipe];
                    let cell = trim_cell(raw, content_start + cell_start, has_escaped_pipe);
                    cell_start = pipe + 1;
                    return Some(cell);
                }
                has_escaped_pipe = true;
                search_start = pipe + 1;
            }

            let raw = &content[cell_start..];
            let cell = trim_cell(raw, content_start + cell_start, has_escaped_pipe);
            cell_start = bytes.len() + 1;
            Some(cell)
        })
    }

    /// Iterates row cells while preserving adjacent unescaped pipe runs as
    /// horizontal spans. A terminal run is kept intact so `value ||` can
    /// express a span even though the final pipe is also the usual row
    /// boundary marker.
    fn table_row_cells_with_spans(line: &'a str) -> impl Iterator<Item = (RowCell<'a>, usize)> {
        let (trimmed, trimmed_start) = whitespace::trim_with_leading(line);
        let mut content_start = trimmed_start;
        let mut content_end = trimmed_start + trimmed.len();
        if line[content_start..content_end].starts_with('|') {
            content_start += 1;
        }
        if content_start < content_end
            && line[content_start..content_end].ends_with('|')
            && !is_escaped_table_pipe(
                &line.as_bytes()[content_start..content_end],
                content_end - content_start - 1,
            )
        {
            let final_pipe = content_end - 1;
            let mut run_start = final_pipe;
            while run_start > content_start
                && line.as_bytes()[run_start - 1] == b'|'
                && !is_escaped_table_pipe(line.as_bytes(), run_start - 1)
            {
                run_start -= 1;
            }
            if run_start == final_pipe {
                content_end -= 1;
            }
        }
        let content = &line[content_start..content_end];
        let bytes = content.as_bytes();
        let mut cell_start = 0;

        std::iter::from_fn(move || {
            if cell_start > bytes.len() {
                return None;
            }

            let mut search_start = cell_start;
            let mut has_escaped_pipe = false;
            while let Some(relative) = memchr(b'|', &bytes[search_start..]) {
                let pipe = search_start + relative;
                if !is_escaped_table_pipe(bytes, pipe) {
                    let raw = &content[cell_start..pipe];
                    let cell = trim_cell(raw, content_start + cell_start, has_escaped_pipe);
                    let mut pipe_count = 1;
                    while pipe + pipe_count < bytes.len()
                        && bytes[pipe + pipe_count] == b'|'
                        && !is_escaped_table_pipe(bytes, pipe + pipe_count)
                    {
                        pipe_count += 1;
                    }
                    // A preserved terminal run is the complete remainder of
                    // the row. Mark the iterator finished after yielding it;
                    // otherwise the next call fabricates an empty cell.
                    cell_start = if pipe + pipe_count == bytes.len() {
                        bytes.len() + 1
                    } else {
                        pipe + pipe_count
                    };
                    return Some((cell, pipe_count));
                }
                has_escaped_pipe = true;
                search_start = pipe + 1;
            }

            let raw = &content[cell_start..];
            let cell = trim_cell(raw, content_start + cell_start, has_escaped_pipe);
            cell_start = bytes.len() + 1;
            Some((cell, 1))
        })
    }
}

/// One cell of a row, trimmed.
struct RowCell<'a> {
    content: &'a str,
    /// Where `content` starts in the row.
    start: usize,
    /// Whether `content` holds a `\|`.
    has_escaped_pipe: bool,
}

fn trim_cell(raw: &str, offset: usize, has_escaped_pipe: bool) -> RowCell<'_> {
    let (content, leading) = whitespace::trim_with_leading(raw);
    RowCell {
        content,
        start: offset + leading,
        has_escaped_pipe,
    }
}

fn delimiter_alignment(cell: &str) -> Option<AlignKind> {
    let trimmed = whitespace::trim(cell);
    let left = trimmed.starts_with(':');
    let right = trimmed.ends_with(':');
    let hyphens = trimmed.strip_prefix(':').unwrap_or(trimmed);
    let hyphens = hyphens.strip_suffix(':').unwrap_or(hyphens);

    if hyphens.is_empty() || !hyphens.bytes().all(|byte| byte == b'-') {
        return None;
    }

    Some(match (left, right) {
        (true, true) => AlignKind::Center,
        (true, false) => AlignKind::Left,
        (false, true) => AlignKind::Right,
        (false, false) => AlignKind::None,
    })
}

#[cfg(test)]
mod tests {
    // Test fixtures deliberately use owned formatting outside parser hot paths.
    #![allow(clippy::disallowed_macros)]

    use super::super::table_cell_source::is_escaped_table_pipe;
    use crate::parser::Parser;

    #[test]
    fn cells_know_whether_they_hold_an_escaped_pipe() {
        let mut escaped = 0;
        for prefix_len in 0..=70 {
            for backslashes in 0..=5 {
                for end in ["", "|", " \\| end", " 日本語 \\| 🙂", "||", "\\\\|x"] {
                    let row = format!(
                        "| {}{}|{end} | b\\|c",
                        "x".repeat(prefix_len),
                        "\\".repeat(backslashes)
                    );
                    let check = |content: &str, has_escaped_pipe| {
                        let bytes = content.as_bytes();
                        let expected = (0..bytes.len())
                            .any(|at| bytes[at] == b'|' && is_escaped_table_pipe(bytes, at));
                        assert_eq!(has_escaped_pipe, expected, "{content:?} in {row:?}");
                        usize::from(expected)
                    };
                    for cell in Parser::table_row_cells_with_offsets(&row) {
                        assert_eq!(&row[cell.start..][..cell.content.len()], cell.content);
                        escaped += check(cell.content, cell.has_escaped_pipe);
                    }
                    for (cell, _) in Parser::table_row_cells_with_spans(&row) {
                        assert_eq!(&row[cell.start..][..cell.content.len()], cell.content);
                        escaped += check(cell.content, cell.has_escaped_pipe);
                    }
                }
            }
        }
        assert!(escaped > 1_000, "{escaped}");
    }
}
