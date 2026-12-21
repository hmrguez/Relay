use super::{Hover, HoverContents, Ide, MarkedString, Page, Preferences, fs};
use gpui::{AppContext, Modifiers, ScrollDelta, ScrollWheelEvent, TestAppContext, point, px, size};

#[gpui::test]
fn long_hover_scrolls(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        let mut prefs = Preferences::default();
        prefs.reduce_motion = true;
        prefs
            .disabled_servers
            .insert("typescript-language-server".into());
        cx.set_global(prefs);
    });
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("sample.ts");
    fs::write(&path, "run();\n".repeat(100)).unwrap();
    let origin = point(px(450.), px(170.));
    let mut entity = None;
    let (_root, cx) = cx.add_window_view(|w, cx| {
        let ide = cx.new(|cx| {
            let mut v = Ide::new(root.path().to_owned(), w, cx);
            v.load_id += 1;
            v.buffer(&path, w, cx).unwrap();
            v.page = Page::File(path.clone());
            v
        });
        entity = Some(ide.clone());
        gpui_component::Root::new(ide, w, cx)
    });
    let ide = entity.unwrap();
    cx.simulate_resize(size(px(1100.), px(720.)));
    cx.simulate_mouse_move(origin, None, Modifiers::default());
    cx.update(|_, cx| {
        ide.update(cx, |v, cx| {
            let body = format!(
                "```typescript\nfunction run(): void\n```\n\n{}",
                "More documentation.\n\n".repeat(40)
            );
            let hover = Hover {
                contents: HoverContents::Scalar(MarkedString::String(body)),
                range: None,
            };
            v.show_docs(
                path,
                v.editor.docs.version.get(),
                origin,
                false,
                Some(hover),
                cx,
            );
        });
    });
    cx.run_until_parked();
    let scroll = cx.update(|_, cx| {
        ide.read(cx)
            .editor
            .docs
            .card
            .as_ref()
            .unwrap()
            .scroll
            .clone()
    });
    let position = scroll.bounds().center();
    cx.simulate_mouse_move(position, None, Modifiers::default());
    cx.simulate_event(ScrollWheelEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), px(-100.))),
        ..Default::default()
    });
    cx.run_until_parked();
    cx.update(|_, cx| assert!(ide.read(cx).editor.docs.card.is_some(), "hover closed"));
    assert_eq!(scroll.offset().y, px(-100.));

    cx.simulate_keystrokes("cmd-i pagedown");
    cx.run_until_parked();
    assert!(scroll.offset().y < px(-100.));
}
