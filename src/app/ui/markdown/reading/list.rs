use super::*;
use ::markdown::{ParseOptions, mdast::Node, to_mdast};

// Keep one editable block, but give each paragraph its own shaped text and
// selection region. The outer marker is already drawn by reading::line.
pub(super) struct Item(Vec<Part>);

struct Part {
    depth: usize,
    marker: Option<String>,
    content: inline::Content,
    offset: isize,
}

impl Item {
    pub(super) fn parse(block: &Block, origin: Origin) -> Option<Self> {
        let source = block.source();
        let Node::Root(root) = to_mdast(&source, &ParseOptions::gfm()).ok()? else {
            return None;
        };
        let [Node::List(list)] = root.children.as_slice() else {
            return None;
        };
        let [Node::ListItem(item)] = list.children.as_slice() else {
            return None;
        };
        let mut parts = Vec::new();
        let mut stack = vec![(item.children.as_slice(), 0, None)];
        while let Some((children, depth, mut marker)) = stack.pop() {
            for (i, node) in children.iter().enumerate() {
                if let Node::List(list) = node {
                    stack.push((&children[i + 1..], depth, None));
                    for child in list.children.iter().rev() {
                        let Node::ListItem(nested) = child else {
                            return None;
                        };
                        let pos = child.position()?;
                        let raw = source.get(pos.start.offset..pos.end.offset)?;
                        let (kind, prefix) = editor::markdown::list::marker(nested, raw);
                        let label = match kind {
                            Kind::Task(true) => "☑",
                            Kind::Task(false) => "☐",
                            Kind::Bullet => "•",
                            _ => prefix.trim(),
                        };
                        stack.push((&nested.children, depth + 1, Some(label.to_owned())));
                    }
                    break;
                }
                let pos = node.position()?;
                let start = pos.start.offset;
                let raw = source.get(start..pos.end.offset)?;
                let prose = match node {
                    Node::Paragraph(p) => inline::Prose::from_nodes(&source, &p.children, origin),
                    _ => None,
                };
                // Prose tracks offsets in the original item. A fallback view
                // instead sees only the source slice for this child.
                let base = if prose.is_some() { 0 } else { start };
                parts.push(Part {
                    depth,
                    marker: marker.take(),
                    content: inline::content(prose, raw, origin),
                    offset: base as isize - block.prefix.len() as isize,
                });
            }
        }
        (!parts.is_empty()).then_some(Self(parts))
    }

    pub(super) fn render(&self, preview: Option<Preview>, w: &mut Window, cx: &mut App) -> Div {
        let mut body = col().w_full();
        for (i, part) in self.0.iter().enumerate() {
            let mut view = preview.clone();
            if let Some(view) = &mut view {
                view.cell = i;
                view.last_cell = i + 1 == self.0.len();
                view.source_offset = part.offset;
            }
            let text = w.with_id(("list-part", i), |w| {
                inline::render_content(part.content.clone(), view, w, cx)
            });
            let line = row()
                .items_start()
                .w_full()
                .when(i > 0, |d| {
                    d.mt(px(if part.marker.is_some() { 2. } else { 10. }))
                })
                .when(part.depth > 0, |d| {
                    d.pl(px(27. * (part.depth - 1) as f32)).child(
                        div()
                            .flex_none()
                            .min_w(px(27.))
                            .pr(px(7.))
                            .text_right()
                            .children(part.marker.clone()),
                    )
                })
                .child(div().flex_1().min_w_0().child(text));
            body = body.child(line);
        }
        body
    }
}

#[cfg(test)]
mod tests {
    use super::{Document, Item, Origin, SharedString, TextStyle, inline};

    #[test]
    fn list_code_uses_the_same_text_padding_and_font_as_paragraphs() {
        let mono = SharedString::from("Mono");
        let base = TextStyle::default();
        for origin in [Origin::Editor, Origin::Chat] {
            let plain = inline::Prose::parse("Run `cargo test`", origin).unwrap();
            let expected = plain.runs(&base, &mono);
            for marker in ["-", "5.", "12)", "- [x]"] {
                let indent = " ".repeat(marker.split_whitespace().next().unwrap().len() + 1);
                let source =
                    format!("{marker} Run\n{indent}`cargo test`\n\n{indent}Run `cargo test`");
                let doc = Document::parse(&source);
                let item = Item::parse(&doc.blocks[0], origin).unwrap();
                assert_eq!(item.0.len(), 2);
                for part in item.0 {
                    let prose = part.content.unwrap();
                    assert_eq!(prose.text, plain.text);
                    let runs = prose.runs(&base, &mono);
                    assert_eq!(runs.len(), expected.len());
                    assert_eq!(runs[1].font, expected[1].font);
                    assert_eq!(runs[1].font.family, mono);
                }
            }
        }
    }

    #[test]
    fn nested_markers_and_paragraphs_stay_in_source_order() {
        let source = "5. Start\n\n   3. `one`\n   9. `two`\n      - `three`\n\n   End";
        let doc = Document::parse(source);
        let item = Item::parse(&doc.blocks[0], Origin::Editor).unwrap();
        let rows: Vec<_> = item
            .0
            .iter()
            .map(|p| (p.depth, p.marker.as_deref()))
            .collect();
        assert_eq!(
            rows,
            [
                (0, None),
                (1, Some("3.")),
                (1, Some("9.")),
                (2, Some("•")),
                (0, None)
            ]
        );
        assert_eq!(item.0[4].content.as_ref().unwrap().text, "End");
    }
}
