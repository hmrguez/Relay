use super::Prose;

#[test]
fn copying_excludes_only_display_padding() {
    let p =
        Prose::parse("**Try `search.ts`**, [then `café`](https://example.com) or `a b`.").unwrap();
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
                    &"Run `cargo test` with **care**.".into(),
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
