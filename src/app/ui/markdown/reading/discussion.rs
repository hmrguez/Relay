use super::*;
use ::markdown::{ParseOptions, mdast::Node, to_mdast};

// Discussion bodies live in narrow panels. Keep parsed blocks scoped to each
// comment so typing in a reply doesn't reparse the whole conversation.
#[derive(IntoElement)]
pub(in crate::app::ui) struct Discussion(pub String);

impl RenderOnce for Discussion {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let parse = || (self.0.clone(), Rc::new(blocks(&self.0)));
        let cache = w.use_keyed_state("discussion-markdown", cx, |_, _| parse());
        if cache.read(cx).0 != self.0 {
            cache.update(cx, |value, _| *value = parse());
        }
        let blocks = cache.read(cx).1.clone();
        read_only(&blocks, 0..blocks.len(), true, None, w, cx)
            .debug_selector(|| "discussion-markdown".into())
            .flex_none()
    }
}

// PR templates and bots embed hidden metadata. Only remove parsed HTML
// comments so examples in code and escaped markers remain literal.
fn blocks(source: &str) -> Vec<Block> {
    if !source.contains("<!--") {
        return Document::message(source);
    }
    let mut options = ParseOptions::gfm();
    let Some(mut visible) = without_comments(source, &options) else {
        return Document::message(source);
    };
    // A block HTML node consumes the whole closing line. Parse any
    // remaining markers as inline HTML so paired markers can wrap Markdown.
    if visible.contains("<!--") {
        options.constructs.html_flow = false;
        if let Some(cleaned) = without_comments(&visible, &options) {
            visible = cleaned;
        }
    }
    if visible.trim().is_empty() {
        return Vec::new();
    }
    Document::message(&visible)
}

fn without_comments(source: &str, options: &ParseOptions) -> Option<String> {
    let root = to_mdast(source, options).ok()?;
    let mut visible = String::new();
    let mut cursor = 0;
    let mut stack = vec![&root];
    while let Some(node) = stack.pop() {
        if let Some(children) = node.children() {
            stack.extend(children.iter().rev());
        }
        let Node::Html(html) = node else { continue };
        let Some(pos) = &html.position else { continue };
        let fragment = source[pos.start.offset..pos.end.offset].trim_start();
        let Some((_, rest)) = fragment
            .strip_prefix("<!--")
            .and_then(|s| s.split_once("-->"))
        else {
            continue;
        };
        visible.push_str(&source[cursor..pos.end.offset - fragment.len()]);
        cursor = pos.end.offset - rest.len();
    }
    if cursor == 0 {
        return None;
    }
    visible.push_str(&source[cursor..]);
    Some(visible)
}

#[cfg(test)]
mod tests {
    use super::{Kind, blocks};

    #[test]
    fn metadata_does_not_hide_markdown_or_add_empty_blocks() {
        let source =
            "<!-- start\r\n\r\nmetadata -->## Summary\r\n<!-- end -->\r\n- [x] café<!-- id -->";
        let result = blocks(source);
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].kind, Kind::Heading(2));
        assert_eq!(result[0].body, "Summary");
        assert_eq!(result[1].kind, Kind::Task(true));
        assert_eq!(result[1].body, "café");
        assert!(blocks("  <!-- one --> <!-- two -->").is_empty());
        assert_eq!(blocks("<!-- a -->**text**<!-- b -->")[0].body, "**text**");
    }

    #[test]
    fn literal_and_unclosed_comments_survive_preview() {
        let source = r"\<!-- escaped --> and `<!-- inline -->`

```html
<!-- code -->
```

<!-- incomplete";
        let result = blocks(source);
        assert_eq!(result[0].body, source.lines().next().unwrap());
        assert_eq!(result[1].kind, Kind::Code);
        assert_eq!(result[1].body, "<!-- code -->");
        assert_eq!(result[2].body, "<!-- incomplete");
    }
}
