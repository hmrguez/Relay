use super::{Line, SourceLine};
use crate::palette::{Token::*, tone};
use gpui::{HighlightStyle, Hsla, combine_highlights};
use similar::{Algorithm, DiffTag, capture_diff_slices_deadline};
use std::ops::Range;
use std::time::{Duration, Instant};
use unicode_segmentation::UnicodeSegmentation;

pub(super) fn highlight(rows: &mut [Line]) {
    let tint = |base, accent| Hsla::from(tone(base)).blend(Hsla::from(tone(accent)).opacity(0.23));
    let removed = tint(REMOVED, DANGER);
    let added = tint(ADDED, SUCCESS);
    // Bound the extra work for large rewrites and minified files.
    let deadline = Instant::now() + Duration::from_millis(100);
    for row in rows.iter_mut().filter(|row| row.changed) {
        let (Some(old), Some(new)) = (&mut row.a, &mut row.b) else {
            continue;
        };
        if old.text == new.text || old.text.len().max(new.text.len()) > 16 * 1024 {
            continue;
        }
        let now = Instant::now();
        if now >= deadline {
            break;
        }
        let until = deadline.min(now + Duration::from_millis(5));
        let (a, left) = tokens(&old.text);
        let (b, right) = tokens(&new.text);
        let diff = capture_diff_slices_deadline(Algorithm::Myers, &a, &b, Some(until));
        if Instant::now() >= until {
            continue;
        }
        let changes = diff.iter().filter(|op| op.tag() != DiffTag::Equal);
        let old_ranges = changes.clone().map(|op| op.old_range());
        let new_ranges = changes.map(|op| op.new_range());
        apply(old, removed, &left, old_ranges);
        apply(new, added, &right, new_ranges);
    }
}

// Group identifiers, but keep punctuation separate so obj.field and calls
// can change one word at a time. Offsets refer to the displayed UTF-8 text.
fn tokens(text: &str) -> (Vec<&str>, Vec<usize>) {
    let mut offsets = Vec::new();
    let mut in_word = false;
    for (i, glyph) in text.grapheme_indices(true) {
        let word = glyph.starts_with(|c: char| c.is_alphanumeric() || c == '_');
        if !word || !in_word {
            offsets.push(i);
        }
        in_word = word;
    }
    offsets.push(text.len());
    let slices = offsets.windows(2).map(|w| &text[w[0]..w[1]]).collect();
    (slices, offsets)
}

fn apply(
    line: &mut SourceLine,
    color: Hsla,
    offsets: &[usize],
    ranges: impl Iterator<Item = Range<usize>>,
) {
    let style = HighlightStyle {
        background_color: Some(color),
        ..Default::default()
    };
    let spans = ranges
        .filter(|r| !r.is_empty())
        .map(|r| (offsets[r.start]..offsets[r.end], style));
    line.styles = combine_highlights(std::mem::take(&mut line.styles), spans).collect();
}
