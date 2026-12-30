use super::*;

impl Prose {
    pub(in super::super) fn parse(source: &str, origin: Origin) -> Option<Self> {
        let Node::Root(root) = to_mdast(source, &ParseOptions::gfm()).ok()? else {
            return None;
        };
        let children = match root.children.as_slice() {
            [Node::Paragraph(p)] => &p.children,
            [Node::Heading(h)] => &h.children,
            _ => return None,
        };
        Self::from_nodes(source, children, origin)
    }

    pub(in super::super) fn from_nodes(
        source: &str,
        children: &[Node],
        origin: Origin,
    ) -> Option<Self> {
        let mut prose = Self::default();
        for node in children {
            prose.push(node, HighlightStyle::default(), source, origin)?;
        }
        Some(prose)
    }

    fn push(
        &mut self,
        node: &Node,
        mut style: HighlightStyle,
        source: &str,
        origin: Origin,
    ) -> Option<()> {
        let start = self.text.len();
        match node {
            Node::Text(s) => self.push_text(&s.value),
            Node::Break(_) => self.text.push('\n'),
            Node::InlineCode(s) => {
                self.text.push('\u{a0}');
                self.push_text(&s.value);
                self.text.push('\u{a0}');
                self.code.push(start..self.text.len());
            }
            Node::Strong(_) => style.font_weight = Some(FontWeight::SEMIBOLD),
            Node::Emphasis(_) => style.font_style = Some(FontStyle::Italic),
            Node::Delete(_) => {
                style.strikethrough = Some(StrikethroughStyle {
                    thickness: px(1.),
                    ..Default::default()
                })
            }
            Node::Link(link) if origin != Origin::Chat || project::Message::web_link(&link.url) => {
                style.underline = Some(UnderlineStyle {
                    thickness: px(1.),
                    ..Default::default()
                });
            }
            // Show non-web targets in chat without making them actionable.
            // File labels in agent replies often contain inline code.
            Node::Link(link) => {
                let pos = node.position()?;
                let mut at = pos.start.offset;
                for child in &link.children {
                    let label = child.position()?;
                    self.literal(source.get(at..label.start.offset)?, at, style);
                    self.push(child, style, source, origin)?;
                    at = label.end.offset;
                }
                self.literal(source.get(at..pos.end.offset)?, at, style);
                return Some(());
            }
            Node::Image(_) | Node::ImageReference(_) | Node::Html(_) if origin == Origin::Chat => {
                let pos = node.position()?;
                self.literal(
                    source.get(pos.start.offset..pos.end.offset)?,
                    pos.start.offset,
                    style,
                );
                return Some(());
            }
            _ => return None,
        }
        if let Some(children) = node.children() {
            for child in children {
                self.push(child, style, source, origin)?;
            }
            if let Node::Link(link) = node {
                self.links.push((start..self.text.len(), link.url.clone()));
            }
        } else {
            self.spans.push((self.text.len() - start, style));
        }
        self.map.add(node, source, start, &self.text[start..])?;
        Some(())
    }

    fn push_text(&mut self, value: &str) {
        if value.contains(['\r', '\n']) {
            self.text
                .push_str(&value.replace("\r\n", " ").replace(['\r', '\n'], " "));
        } else {
            self.text.push_str(value);
        }
    }

    fn literal(&mut self, text: &str, at: usize, style: HighlightStyle) {
        if !text.is_empty() {
            self.map.literal(self.text.len(), at, text.len());
            self.text.push_str(text);
            self.spans.push((text.len(), style));
        }
    }
}
