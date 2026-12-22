use super::{Origin, Prose};

fn chat(source: &str) -> Option<Prose> {
    Prose::parse(source, Origin::Chat)
}

#[test]
fn copying_excludes_only_display_padding() {
    let p = chat("**Try `search.ts`**, [then `café`](https://example.com) or `a b`.").unwrap();
    assert_eq!(p.copy(0..p.text.len()), "Try search.ts, then café or a b.");
    assert_eq!(p.copy(p.code[1].clone()), "café");
    assert_eq!(p.links.len(), 1);
    assert_eq!(p.spans.iter().map(|(n, _)| n).sum::<usize>(), p.text.len());
}

#[gpui::test]
fn chat_drag_copies_text_without_the_inline_padding(cx: &mut gpui::TestAppContext) {
    use gpui::{Modifiers, MouseButton, point, px};
    cx.update(gpui_component::init);
    let (_root, cx) = cx.add_window_view(|w, cx| {
        struct Example;
        impl gpui::Render for Example {
            fn render(
                &mut self,
                w: &mut gpui::Window,
                cx: &mut gpui::Context<Self>,
            ) -> impl gpui::IntoElement {
                super::render(
                    "Run `cargo test` with **care**.",
                    super::Origin::Chat,
                    w,
                    cx,
                )
            }
        }
        use gpui::AppContext;
        gpui_component::Root::new(cx.new(|_| Example), w, cx)
    });
    cx.run_until_parked();
    let bounds = cx.debug_bounds("prose").unwrap();
    let a = point(bounds.left() + px(1.), bounds.center().y);
    let b = point(bounds.right() - px(1.), bounds.center().y);
    let m = Modifiers::default();
    cx.simulate_mouse_move(a, None, m);
    cx.simulate_mouse_down(a, MouseButton::Left, m);
    cx.simulate_mouse_move(b, MouseButton::Left, m);
    cx.simulate_mouse_up(b, MouseButton::Left, m);
    cx.run_until_parked();
    cx.simulate_keystrokes("cmd-c");
    assert_eq!(
        cx.read_from_clipboard().and_then(|v| v.text()).as_deref(),
        Some("Run cargo test with care.")
    );
}

#[test]
fn heading_preserves_leading_emphasis_and_numbered_text() {
    let p = chat("## _Title_ and __bold__ ##").unwrap();
    assert_eq!(p.text, "Title and bold");
    assert_eq!(p.spans[0].1.font_style, Some(gpui::FontStyle::Italic));
    assert!(p.spans[2].1.font_weight.is_some());
    assert_eq!(chat("# 1. Overview").unwrap().text, "1. Overview");
}

#[test]
fn nested_link_styles_stop_at_the_label() {
    let p = chat("é [**_~~`café`~~_**](https://example.com) end").unwrap();
    assert_eq!(p.links[0].0, p.code[0]);
    assert_eq!(p.copy(p.links[0].0.clone()), "café");
    let style = p.spans[1].1;
    assert!(style.underline.is_some());
    assert!(style.strikethrough.is_some());
    assert_eq!(style.font_style, Some(gpui::FontStyle::Italic));
    assert!(style.font_weight.is_some());
    assert_eq!(p.spans[2].1, gpui::HighlightStyle::default());
}

#[test]
fn mixed_chat_prose_keeps_code_links_and_inert_content() {
    let p = chat("[`docs`](https://example.com) ![alt](url) <img> [run](custom://action)").unwrap();
    assert_eq!(
        p.copy(0..p.text.len()),
        "docs ![alt](url) <img> [run](custom://action)"
    );
    assert_eq!(p.links.len(), 1);
    assert_eq!(p.links[0].0, p.code[0]);
}

#[test]
fn table_cell_keeps_leading_emphasis_and_escaped_pipe_in_linked_code() {
    let source = r"| _Name_ | [`a\|b`](https://example.com) |
| --- | --- |";
    let ::markdown::mdast::Node::Root(root) =
        ::markdown::to_mdast(source, &::markdown::ParseOptions::gfm()).unwrap()
    else {
        panic!()
    };
    let cells = root.children[0].children().unwrap()[0].children().unwrap();
    let cell =
        |i: usize| Prose::from_nodes(source, cells[i].children().unwrap(), Origin::Chat).unwrap();
    assert_eq!(cell(0).spans[0].1.font_style, Some(gpui::FontStyle::Italic));
    let p = cell(1);
    assert_eq!(p.copy(p.links[0].0.clone()), "a|b");
    assert_eq!(p.links[0].0, p.code[0]);
}

#[test]
fn heading_runs_combine_weight_italic_link_and_code() {
    use gpui::{FontStyle, FontWeight, TextStyle};
    let p = Prose::parse("# _Run [**`test`**](./guide.md)_ now", Origin::Editor).unwrap();
    let base = TextStyle {
        font_weight: FontWeight::SEMIBOLD,
        ..Default::default()
    };
    let runs = p.runs(&base, &"Mono".into());
    assert_eq!(runs[0].font.weight, FontWeight::SEMIBOLD);
    assert_eq!(runs[1].font.weight, FontWeight::BOLD);
    assert_eq!(runs[1].font.style, FontStyle::Italic);
    assert_eq!(runs[1].font.family.as_ref(), "Mono");
    assert!(runs[1].underline.is_some());
    assert_eq!(runs[2].font, base.font());
    assert!(runs[2].underline.is_none());
}

#[test]
fn code_and_escaped_markers_stay_literal() {
    let p = chat(r"# \_literal\_ `[a](https://example.com)` foo_bar").unwrap();
    assert!(p.links.is_empty());
    assert_eq!(
        p.copy(0..p.text.len()),
        "_literal_ [a](https://example.com) foo_bar"
    );
    assert_eq!(chat("\u{200b}a").unwrap().copy(0..4), "\u{200b}a");
}

#[gpui::test]
fn dragging_inside_a_link_selects_while_clicking_opens_it(cx: &mut gpui::TestAppContext) {
    use gpui::{AppContext, Modifiers, MouseButton, point, px};
    cx.update(gpui_component::init);
    let (_root, cx) = cx.add_window_view(|w, cx| {
        struct Example;
        impl gpui::Render for Example {
            fn render(
                &mut self,
                w: &mut gpui::Window,
                cx: &mut gpui::Context<Self>,
            ) -> impl gpui::IntoElement {
                let doc = super::Document::parse("## _[`cargo test`](https://example.com)_");
                super::super::message(&doc.blocks, w, cx)
            }
        }
        gpui_component::Root::new(cx.new(|_| Example), w, cx)
    });
    cx.run_until_parked();
    let bounds = cx.debug_bounds("prose").unwrap();
    let start = point(bounds.left() + px(1.), bounds.center().y);
    let end = point(bounds.left() + px(52.), bounds.center().y);
    let m = Modifiers::default();
    cx.simulate_mouse_move(start, None, m);
    cx.simulate_mouse_down(start, MouseButton::Left, m);
    cx.simulate_mouse_move(end, MouseButton::Left, m);
    cx.simulate_mouse_up(end, MouseButton::Left, m);
    assert_eq!(cx.opened_url(), None);
    cx.simulate_keystrokes("cmd-c");
    let selection = cx.read_from_clipboard().unwrap().text().unwrap();
    assert!(selection.starts_with("car"), "{selection:?}");
    cx.simulate_click(end, m);
    assert_eq!(cx.opened_url().as_deref(), Some("https://example.com"));
}

#[test]
fn chat_formats_file_labels_but_only_activates_web_links() {
    let p = chat("[`main.rs`](src/main.rs) [`Docs`](HTTPS://example.com)").unwrap();
    assert_eq!(p.copy(0..p.text.len()), "[main.rs](src/main.rs) Docs");
    assert_eq!(p.code.len(), 2);
    assert_eq!(p.links, [(p.code[1].clone(), "HTTPS://example.com".into())]);
}

#[test]
fn wrapped_code_never_highlights_display_padding_by_itself() {
    use super::paint::contains_code;
    let p = chat("after `CRLF`, check the range").unwrap();
    let span = &p.code[0];
    let start = p.text.find("CRLF").unwrap();
    let end = start + 4;
    assert!(!contains_code(0..start, span));
    assert!(!contains_code(end..p.text.len(), span));
    assert!(contains_code(start..end, span));
    assert!(contains_code(0..start + 1, span));
    assert!(contains_code(end - 1..p.text.len(), span));
}
