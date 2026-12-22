use markdown::{ParseOptions, mdast::Node, to_mdast};
use std::{ops::Range, sync::Arc};

// TextView embeds images, parses HTML and hands links to the OS. Session text
// may quote arbitrary project content. Keep those constructs inert, except
// for web links the user explicitly clicks.
fn literal_ranges(text: &str) -> Vec<Range<usize>> {
    let Ok(root) = to_mdast(text, &ParseOptions::gfm()) else {
        return vec![0..text.len()];
    };
    let mut ranges = vec![];
    let mut stack = vec![&root];
    while let Some(node) = stack.pop() {
        let literal = match node {
            Node::Html(_) | Node::Image(_) | Node::ImageReference(_) => true,
            Node::Link(link) => !web(&link.url),
            Node::Definition(def) => !web(&def.url),
            _ => false,
        };
        if literal {
            if let Some(pos) = node.position() {
                ranges.push(pos.start.offset..pos.end.offset);
            }
        } else if let Some(children) = node.children() {
            stack.extend(children.iter().rev());
        }
    }
    ranges
}

fn web(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://")
}

pub(super) fn markdown(text: &Arc<str>) -> Arc<str> {
    if !text.contains(['<', '[']) {
        return text.clone();
    }
    let ranges = literal_ranges(text);
    if ranges.is_empty() {
        return text.clone();
    }
    let mut output = String::new();
    let mut end = 0;
    for range in ranges {
        output.push_str(&text[end..range.start]);
        end = range.end;
        for c in text[range].chars() {
            if c.is_ascii_punctuation() {
                output.push('\\');
            }
            output.push(c);
        }
    }
    output.push_str(&text[end..]);
    // Escaping delimiters can expose additional Markdown constructs.
    if !literal_ranges(&output).is_empty() {
        output = text.lines().map(|line| format!("    {line}\n")).collect();
    }
    output.into()
}

#[test]
fn keeps_web_links_and_code_without_loading_resources() {
    let source = "**hi** [docs](https://example.com)\n\n![image](https://example.com/a.png)\n\n[run](custom://action)\n\n<img src='foo'>\n\n`![sample](file)`";
    let shown = markdown(&source.into());
    assert!(literal_ranges(&shown).is_empty());
    assert!(shown.contains("**hi** [docs](https://example.com)"));
    assert!(shown.contains("`![sample](file)`"));
}
