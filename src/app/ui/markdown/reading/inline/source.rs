use super::*;

#[derive(Default)]
pub(super) struct Map {
    // Leaf runs map caret positions. Enclosing nodes include syntax only
    // when the selection reaches the corresponding edge of the visible text.
    runs: Vec<(Range<usize>, Range<usize>)>,
    markup: Vec<(Range<usize>, Range<usize>)>,
}

impl Map {
    pub(super) fn literal(&mut self, start: usize, raw: usize, len: usize) {
        self.runs.push((start..start + len, raw..raw + len));
    }

    pub(super) fn add(
        &mut self,
        node: &Node,
        source: &str,
        start: usize,
        text: &str,
    ) -> Option<()> {
        let p = node.position()?;
        let raw = p.start.offset..p.end.offset;
        let display = start..start + text.len();
        if node.children().is_some() {
            self.markup.push((display, raw));
            return Some(());
        }
        let mut s = source.get(raw.clone())?;
        let mut value = text;
        let mut i = start;
        let mut j = raw.start;
        let code = matches!(node, Node::InlineCode(_));
        if code {
            let ticks = s.len() - s.trim_start_matches('`').len();
            s = s.get(ticks..s.len().checked_sub(ticks)?)?;
            j += ticks;
            let pad = '\u{a0}'.len_utf8();
            value = &value[pad..value.len() - pad];
            i += pad;
            if s.starts_with(' ') && s.ends_with(' ') && s.len() > value.len() {
                s = &s[1..s.len() - 1];
                j += 1;
            }
            self.markup.push((i..i + value.len(), raw.clone()));
            self.markup.push((display, raw));
        }
        // A hard break can consume multiple bytes for a single newline.
        if s == value || matches!(node, Node::Break(_)) {
            self.runs.push((i..i + value.len(), j..j + s.len()));
            return Some(());
        }
        let (mut vi, mut ri) = (i, j);
        while let Some(c) = value.chars().next() {
            let (shown, consumed) = substitution(s, value, c, code)?;
            if shown != consumed {
                if vi < i {
                    self.runs.push((vi..i, ri..j));
                }
                self.runs.push((i..i + shown, j..j + consumed));
                vi = i + shown;
                ri = j + consumed;
            }
            i += shown;
            j += consumed;
            value = value.get(shown..)?;
            s = s.get(consumed..)?;
        }
        if vi < i {
            self.runs.push((vi..i, ri..j));
        }
        Some(())
    }

    fn raw(&self, selection: Range<usize>) -> Range<usize> {
        if self.runs.is_empty() {
            return selection;
        }
        let offset = |index: usize, end: bool| {
            let probe = index.saturating_sub(usize::from(end));
            if let Some((visible, raw)) = self.runs.iter().find(|(v, _)| v.contains(&probe)) {
                if visible.len() == raw.len() {
                    raw.start + (index - visible.start)
                } else if end {
                    raw.end
                } else {
                    raw.start
                }
            } else {
                self.runs
                    .iter()
                    .rev()
                    .find(|(v, _)| v.end <= index)
                    .map_or(self.runs[0].1.start, |(_, r)| r.end)
            }
        };
        let start = offset(selection.start, false);
        if selection.is_empty() {
            return start..start;
        }
        let mut result = start..offset(selection.end, true);
        for (visible, raw) in &self.markup {
            if selection.start == visible.start && selection.end >= visible.end {
                result.start = raw.start;
            }
            if selection.end == visible.end && selection.start <= visible.start {
                result.end = raw.end;
            }
        }
        result
    }
}

fn substitution(s: &str, value: &str, c: char, code: bool) -> Option<(usize, usize)> {
    if let Some(tail) = s
        .strip_prefix("\r\n")
        .or_else(|| s.strip_prefix(['\r', '\n']))
    {
        // List continuation indentation is absent from the displayed soft break.
        let rest = tail.trim_start_matches([' ', '\t']);
        let kept = if code {
            value
                .bytes()
                .skip(1)
                .take_while(|c| matches!(c, b' ' | b'\t'))
                .count()
                .min(tail.len() - rest.len())
        } else {
            0
        };
        return Some((1, s.len() - rest.len() - kept));
    }
    if let Some(tail) = s.strip_prefix('\\')
        && (!code || c == '|')
        && c.is_ascii_punctuation()
        && tail.starts_with(c)
    {
        return Some((1, 2));
    }
    if !code
        && s.starts_with('&')
        && let Some(n) = s.bytes().take(34).position(|c| c == b';')
    {
        let name = &s[1..n];
        if let Some(decoded) = ::markdown::decode_named(name, true)
            && value.starts_with(&decoded)
        {
            return Some((decoded.len(), n + 1));
        }
        if let Some(number) = name.strip_prefix('#') {
            let (digits, radix) = number
                .strip_prefix(['x', 'X'])
                .map_or((number, 10), |x| (x, 16));
            if u32::from_str_radix(digits, radix).is_ok()
                && value.starts_with(&::markdown::decode_numeric(digits, radix))
            {
                return Some((c.len_utf8(), n + 1));
            }
        }
    }
    Some((c.len_utf8(), s.chars().next()?.len_utf8()))
}

pub(super) fn register(view: Preview, layout: TextLayout, prose: Arc<Prose>) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |_, _, w, _| {
            let bounds = layout.bounds();
            let align = w.text_style().text_align;
            view.register(
                bounds,
                prose.text.len(),
                move |mut p| {
                    if align != TextAlign::Left
                        && let Some(line) = layout.line_layout_for_index(0)
                    {
                        let spare = (bounds.size.width - line.unwrapped_layout.width).max(px(0.));
                        p.x -= if align == TextAlign::Center {
                            spare / 2.
                        } else {
                            spare
                        };
                    }
                    layout.index_for_position(p).unwrap_or_else(|i| i)
                },
                move |r| prose.map.raw(r),
            );
        },
    )
    .absolute()
    .inset_0()
}

#[cfg(test)]
mod tests {
    use super::{Origin, Prose};
    #[test]
    fn chat_maps_literal_targets_and_images_after_formatting() {
        let source = "See **file** [`café`](./guide.md) ![alt](url) <img>";
        let p = Prose::parse(source, Origin::Chat).unwrap();
        for (shown, raw) in [
            ("café", "`café`"),
            ("./guide.md", "./guide.md"),
            ("![alt](url) <img>", "![alt](url) <img>"),
        ] {
            let start = p.text.find(shown).unwrap();
            assert_eq!(source.get(p.map.raw(start..start + shown.len())), Some(raw));
        }
    }

    #[test]
    fn raw_ranges_survive_display_substitutions() {
        for (source, selected, expected) in [
            (
                "See [**guide**](./README.md) here",
                "guide",
                "[**guide**](./README.md)",
            ),
            ("See [**guide**](./README.md) here", "uid", "uid"),
            ("Use `café` now", "café", "`café`"),
            ("Use `café` now", "afé", "afé"),
            ("See **guide** here", "See ", "See "),
            ("See **guide** here", "gui", "gui"),
            ("x &amp; y", "y", "y"),
            ("x &amp; y", "&", "&amp;"),
            ("A \\* and &#x1F600; here", "* and 😀", "\\* and &#x1F600;"),
            ("A  \r\nnew line", "new", "new"),
            ("Run\n   café `now`", "café", "café"),
            ("Run\r\n   café `now`", "café", "café"),
        ] {
            let p = Prose::parse(source, Origin::Editor).unwrap();
            let start = p.text.find(selected).unwrap();
            let raw = p.map.raw(start..start + selected.len());
            assert_eq!(source.get(raw), Some(expected), "{source:?}");
        }
    }
}
