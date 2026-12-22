use markdown::{ParseOptions, mdast::Node, to_mdast};
use std::ops::Range;

// TextView embeds images, parses HTML and hands links to the OS. Session text
// may quote arbitrary project content. Keep those constructs inert, except
// for web links the user explicitly clicks.
fn literal_ranges(text: &str) -> Vec<Range<usize>> {
    let Ok(root) = to_mdast(text, &ParseOptions::gfm()) else {
        return std::iter::once(0..text.len()).collect();
    };
    let mut ranges = vec![];
    let mut stack = vec![&root];
    while let Some(node) = stack.pop() {
        let literal = match node {
            Node::Html(_) | Node::Image(_) | Node::ImageReference(_) => true,
            Node::Link(link) => !super::Message::web_link(&link.url),
            Node::Definition(def) => !super::Message::web_link(&def.url),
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

impl super::Message {
    pub fn web_link(url: &str) -> bool {
        url.split_once("://").is_some_and(|(scheme, _)| {
            scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http")
        })
    }
}

pub(super) fn markdown(text: &str) -> String {
    if !text.contains(['<', '[']) {
        return text.to_owned();
    }
    let ranges = literal_ranges(text);
    if ranges.is_empty() {
        return text.to_owned();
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
    output
}

#[test]
fn keeps_web_links_and_code_without_loading_resources() {
    let source = "**hi** [docs](https://example.com)\n\n![image](https://example.com/a.png)\n\n[run](custom://action)\n\n<img src='foo'>\n\n`![sample](file)`";
    let shown = markdown(source);
    assert!(literal_ranges(&shown).is_empty());
    assert!(shown.contains("**hi** [docs](https://example.com)"));
    assert!(shown.contains("`![sample](file)`"));
}
