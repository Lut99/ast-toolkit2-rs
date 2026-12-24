//  UTF8 RENDERER.rs
//    by Lut99
//
//  Description:
//!   
//

use std::borrow::Cow;
use std::fmt;
use std::hash::{BuildHasher, RandomState};
use std::path::{Component, Path, PathBuf};

use unicode_segmentation::UnicodeSegmentation;

use super::super::super::annots::Severity;
use super::super::StyledWrite;
use super::super::formatter::replace::AftReplaceFormatter;
use super::super::formatter::{main, replace, sourceless};
use super::super::messages::LineAnnot;
use super::Renderer;
use crate::loc::{Length, Range};
use crate::sources::{Source, Sources};


/***** HELPER FUNCTIONS *****/
/// Retrieves the given range from a source.
#[track_caller]
fn get_slice<'s, 'r>(source: &'s Source<'r>, range: impl Into<Range>) -> &'s [u8] {
    // Check if we've cached enough
    let range = range.into().contextualize(source.len());
    let Some(cached) = source.cached_range() else { panic!("Please call `Sources::load({}, {range})` first before rendering", source.id()) };
    if !cached.overarches(range) {
        panic!("Please call `Sources::load({}, {range})` first before rendering", source.id());
    }

    // Compute how to slice the range
    let start = (range.pos - cached.pos) as usize;
    let end = start + range.len.fixed() as usize;
    &source.cached()[start..end]
}



/// Internals of [`relative_path_fmt()`] that doesn't interact with the IO/FS for testing.
fn _relative_path_fmt(cwd: PathBuf, name: PathBuf) -> String {
    // Find the common prefix part
    let mut name = name.components().peekable();
    let mut cwd = cwd.components().peekable();
    while name.peek() == cwd.peek() {
        name.next();
        cwd.next();
    }

    // `i` points to EITHER the first component where they differ, OR the end of either of them
    if cwd.peek().is_none() {
        // Neat, that's precisely what we were hoping for! Return the relative path
        [Component::CurDir].into_iter().chain(name).collect::<PathBuf>().to_string_lossy().into_owned()
    } else {
        // They differ. Join them into one path
        cwd.into_iter().map(|_| Component::ParentDir).chain(name).collect::<PathBuf>().to_string_lossy().into_owned()
    }
}

/// Implementation of [`Utf8Renderer::relative_path_fmt`] that doesn't depend on [`Utf8Renderer`]'s
/// generics.
#[inline]
fn relative_path_fmt(name: &str) -> Cow<'_, str> {
    // First, canonicalize the path
    let pname = Path::new(name);
    let Ok(pname) = pname.canonicalize() else { return Cow::Borrowed(name) };

    // Our job is to get the CWD
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(_) => return Cow::Borrowed(name),
    };
    let cwd = match cwd.canonicalize() {
        Ok(cwd) => cwd,
        Err(_) => return Cow::Borrowed(name),
    };

    // Pass to the logic
    Cow::Owned(_relative_path_fmt(cwd, pname))
}





/***** LIBRARY *****/
/// A renderer for showing binary source code in a hexgrid.
pub struct Utf8Renderer<'s, 'r, R = RandomState> {
    max_line_width: usize,
    sources: &'s Sources<'r, R>,
    name_fmt: Box<dyn for<'a> Fn(&'a str) -> Cow<'a, str>>,
}

// Constructors
impl<'s, 'r, R> Utf8Renderer<'s, 'r, R> {
    /// Constructor for the Utf8Renderer.
    ///
    /// This version will automatically decide to make existing paths relative to the CWD.
    /// Call [`Utf8Renderer::with_name_fmt()`] to do something else.
    ///
    /// # Arguments
    /// - `max_line_width`: The maximum line width to render.
    /// - `sources`: A [`Sources]` able to map source IDs to actual texts.
    #[inline(always)]
    pub fn new(max_line_width: usize, sources: &'s Sources<'r, R>) -> Self { Self::with_name_fmt(max_line_width, sources, relative_path_fmt) }

    /// Constructor for the Utf8Renderer where you get to device how to show paths.
    ///
    /// # Arguments
    /// - `max_line_width`: The maximum line width to render.
    /// - `sources`: A [`Sources]` able to map source IDs to actual texts.
    /// - `name_fmt`: A function taking a `name` of a source and potentially transforms it before
    ///   showing the name. See, for example, [`Utf8Renderer::relative_path_fmt`].
    #[inline]
    pub fn with_name_fmt(max_line_width: usize, sources: &'s Sources<'r, R>, name_fmt: impl 'static + for<'a> Fn(&'a str) -> Cow<'a, str>) -> Self {
        Self { max_line_width, sources, name_fmt: Box::new(name_fmt) }
    }
}

// Formatters
impl<'s, 'r> Utf8Renderer<'s, 'r, ()> {
    /// Helper function that takes the name of a source and does nothing with it.
    ///
    /// Used when you don't want any special formatting in [`Utf8Renderer::new()`].
    ///
    /// # Arguments
    /// - `name`: The name to (not) change.
    ///
    /// # Returns
    /// `name`.
    #[inline(always)]
    pub const fn identity_fmt(name: &str) -> Cow<'_, str> { Cow::Borrowed(name) }

    /// Helper function that takes the name of a source and makes, if it's an existing path, it
    /// relative to the current working directory.
    ///
    /// # Returns
    /// The given `name`, unless it happens to be an existing path - then it's changed to be
    /// relative to CWD instead.
    ///
    /// If we failed to get the CWD, the name is returned as-is too.
    #[inline(always)]
    pub fn relative_path_fmt(name: &str) -> Cow<'_, str> { relative_path_fmt(name) }
}

// Auxillary
impl<'s, 'r, R: BuildHasher> Utf8Renderer<'s, 'r, R> {
    /// Converts a range into the correct lines and positions relative to the lines.
    ///
    /// # Arguments
    /// - `source_id`: The ID of the source to map for.
    /// - `ranges`: The list of ranges to map.
    ///   position!
    #[track_caller]
    fn range_to_2d(&self, source_id: u64, ranges: impl IntoIterator<Item = Range>) -> Vec<Vec<(u64, (usize, usize))>> {
        // Run the sizes and sort them
        let mut ranges: Vec<(usize, Range)> = ranges.into_iter().enumerate().collect();
        ranges.sort_by_key(|(_, r)| r.pos);

        // Pad empty ranges to be at least 1 to always render something
        for (_, range) in &mut ranges {
            if range.len == Length::Fixed(0) {
                range.len = Length::Fixed(1);
            }
        }

        // Find the last possible range end and get the source text up to that point
        let source = self.sources.get(source_id).unwrap();
        let source_len = source.len();
        let total_end = ranges.iter().map(|(_, r)| r.len.fixed_map(|len| r.pos + len).fixed_or(source_len)).max().unwrap_or(0);
        let text: &[u8] = get_slice(source, ..total_end);
        let stext = String::from_utf8_lossy(text);

        // Go through the source text and split ranges as we encounted them
        let mut res: Vec<Vec<(u64, (usize, usize))>> = (0..ranges.len()).map(|_| Vec::new()).collect();
        let mut ranges_buf: Vec<(usize, Range)> = Vec::with_capacity(ranges.len());
        let mut doing: Vec<(usize, u64, usize, u64)> = Vec::with_capacity(ranges.len());
        let mut doing_buf: Vec<(usize, u64, usize, u64)> = Vec::with_capacity(ranges.len());
        let mut line: u64 = 1;
        let mut col: usize = 0;
        for (i, c) in stext.grapheme_indices(true) {
            // Consider adding new ranges to track
            ranges_buf.clear();
            for (pos, range) in ranges.drain(..) {
                // NOTE: Because graphemes may be multiple bytes, if the range starts halfway
                // somehow, we may have skipped over the start of the range.
                if i as u64 >= range.pos {
                    doing.push((pos, line, col, range.len.fixed_map(|len| range.pos + len).fixed_or(source_len)));
                    continue;
                }
                ranges_buf.push((pos, range));
            }
            std::mem::swap(&mut ranges, &mut ranges_buf);

            // Process all ranges that are being tracked
            doing_buf.clear();
            for (pos, line, start, end) in doing.drain(..) {
                if i as u64 >= end {
                    res[pos].push((line, (start, col - start)));
                    continue;
                }
                doing_buf.push((pos, line, start, end));
            }
            std::mem::swap(&mut doing, &mut doing_buf);

            // Handle newlines occurring
            if c == "\r\n" || c == "\n" {
                // Linebreak all still-in-progress ranges
                for (pos, line, start, _) in &mut doing {
                    res[*pos].push((*line, (*start, col - *start)));
                    *line += 1;
                    *start = 0;
                }

                // Reset the counters
                line += 1;
                col = 0;
            } else {
                col += 1;
            }
        }

        // Flush remaining items
        for (pos, line, start, _) in doing {
            res[pos].push((line, (start, col - start)));
        }

        // Done
        res
    }

    /// Writes a source line to some formatter.
    fn write_line(&self, mut f: impl StyledWrite, source_id: u64, mut line: u64, ranges: Vec<(Severity, (usize, usize))>) -> fmt::Result {
        // Load the entire source (to look for the entire line)
        let source = self.sources.get(source_id).unwrap();
        let mut text: &[u8] = get_slice(source, ..);

        // Quickly search up until the correct line number
        let mut line_start: usize = 0;
        while line_start < text.len() {
            if line == 1 {
                break;
            }
            if text[line_start] == b'\n' {
                line -= 1;
            }
            line_start += 1;
        }
        text = &text[line_start..];

        // Search until line's end
        let mut line_end: usize = 0;
        while line_end < text.len() {
            if text[line_end] == b'\n' {
                break;
            }
            line_end += 1;
        }
        text = &text[..line_end];

        // Now write that source line with correct parts highlighted
        for (col, c) in String::from_utf8_lossy(text).graphemes(true).enumerate() {
            if let Some((sev, _)) = ranges.iter().find(|(_, (pos, len))| col >= *pos && col < *pos + *len) {
                f.write_highlighted(*sev, c)?;
            } else {
                f.write_base(c)?;
            }
        }

        // Done
        Ok(())
    }

    /// Writes a source line to some formatter with replacements.
    fn write_replaced_lines(
        &self,
        f: &mut AftReplaceFormatter<'_, '_, '_>,
        source_id: u64,
        mut line: u64,
        range: (usize, usize),
        repl: &[u8],
    ) -> fmt::Result {
        // Load the entire source (to look for the entire line)
        let source = self.sources.get(source_id).unwrap();
        let mut text: &[u8] = get_slice(source, ..);

        // Quickly search up until the correct line number
        let mut l = line;
        let mut line_start: usize = 0;
        while line_start < text.len() {
            if l == 1 {
                break;
            }
            if text[line_start] == b'\n' {
                l -= 1;
            }
            line_start += 1;
        }
        text = &text[line_start..];

        // Search until line's end
        let mut line_end: usize = 0;
        while line_end < text.len() {
            if text[line_end] == b'\n' {
                line_end += 1;
                break;
            }
            line_end += 1;
        }
        text = &text[..line_end];

        // Now first write the first source
        let ssource = String::from_utf8_lossy(text);
        let mut col: usize = 0;
        let mut iter = ssource.graphemes(true);
        let mut fline = f.start_line(&line.to_string())?;
        while col < range.0 {
            fline.write_base(iter.next().unwrap())?;
            col += 1;
        }
        // Write everything replaced
        let mut newline_printed = false;
        for &b in repl {
            if b == b'\n' {
                fline.finish()?;
                line += 1;
                fline = f.start_line(&line.to_string())?;
                newline_printed = true;
            } else {
                fline.write_highlighted(Severity::Suggestion, char::from_u32(b as u32).unwrap_or(char::REPLACEMENT_CHARACTER))?;
                newline_printed = false;
            }
        }
        if range.1 > 0 {
            iter.nth(range.1 - 1);
        }
        // Write the aftermath
        for c in &mut iter {
            fline.write_base(c)?;
            newline_printed = false;
        }
        if !newline_printed {
            fline.finish()?;
        }

        // Done
        Ok(())
    }
}

// Renderer
impl<'s, 'r, R: BuildHasher> Renderer<u8> for Utf8Renderer<'s, 'r, R> {
    fn render_main<'d>(&self, mut f: main::Formatter<'d, '_>, msg: main::Message<'d>) -> fmt::Result {
        // Count the overall largest line number
        // Yes this is very expensive. No there's not a better way to do this. Screw UTF-8!
        let max_line_no: u64 = msg
            .snippets
            .iter()
            .map(|s| {
                let source = self.sources.get(s.source_id).unwrap();
                let text: &[u8] = get_slice(source, ..);
                (text.into_iter().copied().filter(|b| *b == b'\n').count() + 1) as u64
            })
            .max()
            .unwrap_or(0);
        let max_line_no_width = if max_line_no > 0 { 1 + max_line_no.ilog10() as usize } else { 1 };

        // Start with the main header
        f.set_max_line_width(self.max_line_width);
        let mut message = f.start_message(msg.sev, msg.code, msg.msg, msg.notes)?;
        message.set_max_line_no_width(max_line_no_width);

        // Dive into the snippets
        let mut extra_notes = Vec::new();
        for mut snip in msg.snippets {
            // Filter out annotations that would be out-of-range
            let source = self.sources.get(snip.source_id).unwrap();
            let source_len = source.len();
            snip.annots = snip.annots.into_iter().filter(|a| a.range.pos < source_len).collect();

            // Skip the snippet if there are no annotations
            let name: &str = self.sources.get_name_of(snip.source_id).unwrap();
            let name: Cow<str> = (self.name_fmt)(name);
            if snip.annots.is_empty() {
                message.write_unannot_snippet(&name)?;
                continue;
            }

            // First, get the relevant source as zero or more lines
            // A bit of gymnastics has to happen here to group the annotations together on the same
            // lines.
            let ranges = self.range_to_2d(snip.source_id, snip.annots.iter().map(|a| a.range));
            let loc: String = format!("{}:{}:{}", name, ranges[0][0].0, ranges[0][0].1.0 + 1);
            let mut annots_by_line = Vec::<(Option<u64>, Vec<LineAnnot>)>::new();
            for (annot, ranges) in snip.annots.into_iter().zip(ranges) {
                for (annot, (line, _)) in annot.split_over_lines(ranges.iter().map(|(_, range)| *range)).into_iter().zip(ranges) {
                    match annots_by_line.iter_mut().find(|(l, _)| l.unwrap() == line) {
                        Some(annots) => annots.1.push(annot),
                        None => annots_by_line.push((Some(line), vec![annot])),
                    }
                }
            }
            annots_by_line.sort_by_key(|(l, _)| *l);

            // Insert missing lines, OR insert a "break" line without annotations.
            let mut prev = annots_by_line.first().map(|(l, _)| l.unwrap());
            let mut i: usize = 0;
            while i < annots_by_line.len() {
                let l = annots_by_line[i].0.unwrap();
                let p = prev.unwrap();
                if p + 2 == l {
                    // There's precisely one line missing. Add it without annotations!
                    annots_by_line.insert(i, (Some(p + 1), Vec::new()));
                    i += 1;
                } else if p + 3 == l {
                    // There's precisely two lines missing. Add them without annotations!
                    annots_by_line.insert(i, (Some(p + 1), Vec::new()));
                    annots_by_line.insert(i + 1, (Some(p + 2), Vec::new()));
                    i += 2;
                } else if p + 3 < l {
                    // There's more than two lines missing. Add the break
                    annots_by_line.insert(i, (None, Vec::new()));
                    i += 2;
                }
                i += 1;
                prev = Some(l);
            }

            // Start a snippet and go over all lines to draw them
            let mut snippet = message.start_snippet(&loc)?;
            for (l, mut annots) in annots_by_line {
                annots.sort_by_key(|a| a.range.0);

                if let Some(l) = l {
                    // Write the source line
                    let mut line = snippet.start_source_line(&l.to_string())?;
                    self.write_line(&mut line, snip.source_id, l, annots.iter().map(|a| (a.sev, a.range)).collect())?;
                    line.finish()?;

                    // Write the annotation line
                    let mut lines = snippet.start_annot_lines();
                    let extra_notes_len = extra_notes.len();
                    extra_notes.extend(lines.write_annots(extra_notes_len, annots)?);
                    lines.finish();
                } else {
                    // Write the break line to indicate there's source skipped
                    snippet.write_break_line()?;
                }
            }

            // Finish writing the snippet
            snippet.finish()?;
        }

        message.finish(&extra_notes)?;
        Ok(())
    }

    fn render_replace<'d>(&self, mut f: replace::Formatter<'d, '_>, msg: replace::Message<'d, u8>) -> fmt::Result {
        // First, get the relevant source as zero or more lines
        let ranges = self.range_to_2d(msg.source_id, [msg.range]);
        let ranges = ranges.into_iter().next().unwrap();

        // Compute the loc and relevant information
        let max_line_no = ranges.iter().map(|(l, _)| l).copied().max().unwrap_or(0);
        let max_line_no_width = if max_line_no > 0 { 1 + max_line_no.ilog10() as usize } else { 1 };
        let name: &str = self.sources.get_name_of(msg.source_id).unwrap();
        let loc: String = format!("{}:{}:{}", name, ranges[0].0, ranges[0].1.0 + 1);

        // Then, write the message & snippet headers
        f.set_max_line_width(self.max_line_width);
        let mut message = f.start_message(msg.sev, msg.msg)?;
        let mut snippet = message.start_snippet(max_line_no_width, &loc)?;

        // First off, write the old source text...
        let mut pre = snippet.start_pre_replace();
        for (l, (pos, len)) in &ranges {
            let mut line = pre.start_line(&l.to_string())?;
            self.write_line(&mut line, msg.source_id, *l, vec![(Severity::Error, (*pos, *len))])?;
            line.finish()?;
        }
        pre.finish();

        // ...and then the new
        let mut pre = snippet.start_aft_replace();
        for (l, (pos, len)) in ranges {
            self.write_replaced_lines(&mut pre, msg.source_id, l, (pos, len), msg.repl)?;
        }
        pre.finish();

        // Finish everything up and done is Cees
        snippet.finish()?;
        message.finish();
        Ok(())
    }

    fn render_sourceless<'d>(&self, mut f: sourceless::Formatter<'d, '_>, msg: sourceless::Message<'d>) -> fmt::Result {
        f.set_max_line_width(self.max_line_width);
        f.write_message(msg.sev, msg.msg)
    }
}





/***** TESTS *****/
#[cfg(test)]
mod tests {
    use super::*;
    use crate::loc::Length;

    #[test]
    fn relative_path_fmt() {
        assert_eq!(_relative_path_fmt("/home/foo".into(), "/home/foo/source.txt".into()), "./source.txt");
        assert_eq!(_relative_path_fmt("/home/foo".into(), "/home/foo/bar/source.txt".into()), "./bar/source.txt");
        assert_eq!(_relative_path_fmt("/home/foo".into(), "/home/source.txt".into()), "../source.txt");
        assert_eq!(_relative_path_fmt("/home/foo".into(), "/source.txt".into()), "../../source.txt");
        assert_eq!(_relative_path_fmt("/home/foo".into(), "/root/source.txt".into()), "../../root/source.txt");
    }

    #[test]
    fn range_to_2d() {
        // Prepare an example source text
        let mut sources = Sources::new();
        let id: u64 = sources.add_bytes("ex1", b"Hello, world!\nHallo, wereld!\nGuten tag, werld!\n").id();
        let layouter = Utf8Renderer::new(100, &sources);

        let range = Range { pos: 0, len: Length::Fixed(1) };
        assert_eq!(layouter.range_to_2d(id, vec![range]), vec![vec![(1, (0, 1))]]);
        let range = Range { pos: 0, len: Length::Fixed(13) };
        assert_eq!(layouter.range_to_2d(id, vec![range]), vec![vec![(1, (0, 13))]]);
        let range = Range { pos: 11, len: Length::Fixed(2) };
        assert_eq!(layouter.range_to_2d(id, vec![range]), vec![vec![(1, (11, 2))]]);
        let range = Range { pos: 14, len: Length::Fixed(14) };
        assert_eq!(layouter.range_to_2d(id, vec![range]), vec![vec![(2, (0, 14))]]);
        let range = Range { pos: 11, len: Length::Fixed(17) };
        assert_eq!(layouter.range_to_2d(id, vec![range]), vec![vec![(1, (11, 2)), (2, (0, 14))]]);
        let range = Range { pos: 11, len: Length::Fixed(35) };
        assert_eq!(layouter.range_to_2d(id, vec![range]), vec![vec![(1, (11, 2)), (2, (0, 14)), (3, (0, 17))]]);
        let range = Range { pos: 0, len: Length::Indefinite };
        assert_eq!(layouter.range_to_2d(id, vec![range]), vec![vec![(1, (0, 13)), (2, (0, 14)), (3, (0, 17)), (4, (0, 0))]]);
        let range = Range { pos: 11, len: Length::Indefinite };
        assert_eq!(layouter.range_to_2d(id, vec![range]), vec![vec![(1, (11, 2)), (2, (0, 14)), (3, (0, 17)), (4, (0, 0))]]);
        let ranges = [Range { pos: 0, len: Length::Fixed(13) }, Range { pos: 29, len: Length::Fixed(17) }];
        assert_eq!(layouter.range_to_2d(id, ranges), vec![vec![(1, (0, 13))], vec![(3, (0, 17))]]);
        let range = Range { pos: 0, len: Length::Fixed(47) };
        assert_eq!(layouter.range_to_2d(id, vec![range]), vec![vec![(1, (0, 13)), (2, (0, 14)), (3, (0, 17)), (4, (0, 0))]]);
        let range = Range { pos: 0, len: Length::Fixed(48) };
        assert_eq!(layouter.range_to_2d(id, vec![range]), vec![vec![(1, (0, 13)), (2, (0, 14)), (3, (0, 17)), (4, (0, 0))]]);

        let range = Range { pos: 0, len: Length::Fixed(0) };
        assert_eq!(layouter.range_to_2d(id, vec![range]), vec![vec![(1, (0, 1))]]);
        let ranges = [Range { pos: 1, len: Length::Fixed(0) }, Range { pos: 0, len: Length::Fixed(3) }];
        assert_eq!(layouter.range_to_2d(id, ranges), vec![vec![(1, (1, 1))], vec![(1, (0, 3))]]);
    }

    #[test]
    fn range_to_2d_nonascii() {
        // Prepare an example source text with complex characters
        let mut sources = Sources::new();
        let id: u64 = sources.add_bytes("ex1", "Money\nMoney €\nMoney\n".as_bytes()).id();
        let layouter = Utf8Renderer::new(100, &sources);

        let range = Range { pos: 16, len: Length::Fixed(1) };
        assert_eq!(layouter.range_to_2d(id, vec![range]), vec![vec![(3, (0, 1))]]);
    }
}
