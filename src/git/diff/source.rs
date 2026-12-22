use std::path::Path;

#[cfg(test)]
mod tests;

const TAB_SPACES: &str = "    ";

pub struct SourceLine {
    pub number: usize,
    pub text: String,
    pub styles: Vec<(std::ops::Range<usize>, gpui::HighlightStyle)>,
}
// Parse the entire revision once, so JSX, template literals and multiline
// comments keep their context even when only one hunk is visible.
pub(super) fn highlighted(
    text: &str,
    path: &str,
    theme: &gpui_component::highlighter::HighlightTheme,
) -> Vec<Option<SourceLine>> {
    use gpui_component::{highlighter::SyntaxHighlighter, input::Rope};
    let text = text.replace('\t', TAB_SPACES);
    let mut syntax = SyntaxHighlighter::new(crate::language::for_path(Path::new(path)).syntax);
    let source = Rope::from(text.as_str());
    syntax.update(None, &source);
    let runs = syntax.styles(&(0..source.len()), theme);
    let mut offset = 0;
    let mut first = 0;
    text.split_inclusive('\n')
        .enumerate()
        .map(|(i, raw)| {
            let text = raw.trim_end_matches(['\r', '\n']);
            let end = offset + text.len();
            while first < runs.len() && runs[first].0.end <= offset {
                first += 1
            }
            let mut styles = vec![];
            for (r, style) in &runs[first..] {
                if r.start >= end {
                    break;
                }
                let start = r.start.max(offset);
                let stop = r.end.min(end);
                if start < stop {
                    styles.push((start - offset..stop - offset, *style))
                }
            }
            // Offsets into the full revision include the original line ending.
            offset += raw.len();
            Some(SourceLine {
                number: i + 1,
                text: text.to_owned(),
                styles,
            })
        })
        .collect()
}
