use super::*;
#[test]
fn block_edits_preserve_unrelated_source() {
    let s = "# 🦀\r\n\r\n* [X] café\r\n* next\r\n\r\n```rs\r\nfn main() {}\r\n```\r\n";
    let mut doc = Document::parse(s);
    assert_eq!(doc.source(), s);
    assert_eq!(doc.blocks[1].kind, Kind::Task(true));
    assert_eq!(doc.blocks[3].body, "fn main() {}");
    doc.blocks[1].body = "done".into();
    assert_eq!(doc.source(), s.replace("café", "done"));
}

#[test]
fn drag_and_delete_preserve_boundaries() {
    let mut doc = Document::parse("one\n\ntwo\n\nthree\n");
    doc.move_to(0, 2);
    assert_eq!(doc.source(), "two\n\nthree\n\none\n");
    doc.remove(0);
    assert_eq!(doc.source(), "three\n\none\n");
}

#[test]
fn task_before_a_paragraph_keeps_its_checkbox() {
    let source = "- [ ] first\n- [x] last\n\n#🚀\n----\n";
    let doc = Document::parse(source);
    assert_eq!(doc.source(), source);
    assert_eq!(doc.blocks[1].kind, Kind::Task(true));
}

#[test]
fn complex_blocks_round_trip_unchanged() {
    for s in [
        "",
        "  ",
        "* a\n  * nested\n* b",
        "|a|b|\n|--|--|\n|1|2|",
        "> hello\n> world",
        "```rust\n```",
        "    indented\n    code\n",
        "# Title\n\n[link][id]\n\n[id]: https://example.com",
    ] {
        assert_eq!(Document::parse(s).source(), s);
    }
}

#[test]
fn heading_markers_survive_edits_around_inline_styles() {
    for s in ["  ##  _café_  ##", "_café_\r\n----", "##\t_café_"] {
        let source = format!("Before\r\n\r\n{s}\r\n");
        let mut doc = Document::parse(&source);
        assert_eq!(doc.blocks[1].kind, Kind::Heading(2));
        assert_eq!(doc.blocks[1].body, "_café_");
        doc.blocks[1].body = "**tea**".into();
        assert_eq!(doc.source(), source.replace("_café_", "**tea**"));
    }
}
