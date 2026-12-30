use super::Kind;
use markdown::mdast::{ListItem, Node};

// Each item is its own preview row. Keep its actual marker even when
// the content begins on or extends onto another line.
pub fn marker<'a>(item: &ListItem, source: &'a str) -> (Kind, &'a str) {
    let offset = item.position.as_ref().unwrap().start.offset;
    let first = item.children.first().and_then(Node::position);
    let mut start = first.map_or(source.len(), |p| p.start.offset - offset);
    let kind = if let Some(done) = item.checked {
        Kind::Task(done)
    } else {
        // GFM leaves an empty checkbox in the paragraph.
        let rest = &source[start..];
        if rest.starts_with("[ ] ") || rest.starts_with("[x] ") || rest.starts_with("[X] ") {
            start += 4;
            Kind::Task(!rest.starts_with("[ ] "))
        } else if source
            .trim_start()
            .starts_with(|c: char| c.is_ascii_digit())
        {
            Kind::Number
        } else {
            Kind::Bullet
        }
    };
    (kind, &source[..start])
}
