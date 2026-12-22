use super::{A, EditorAction, Ide, Page, Panel, Preferences, fs};
use gpui::{
    AppContext, Modifiers, ScrollDelta, ScrollWheelEvent, TestAppContext, VisualTestContext, point,
    px, size,
};

#[gpui::test]
fn editor_wrap_tracks_source_and_preview_independently(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        let mut prefs = Preferences::default();
        prefs.reduce_motion = true;
        cx.set_global(prefs);
    });
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("test.md");
    let source = "Read **this** long paragraph with `code`. ".repeat(9);
    fs::write(&path, &source).unwrap();
    let mut ide = None;
    let (_root, cx) = cx.add_window_view(|w, cx| {
        let entity = cx.new(|cx| {
            let mut v = Ide::new(root.path().to_owned(), w, cx);
            v.load_id += 1;
            v.ready = true;
            v.panel = Panel::Hidden;
            v.options.preferences_dir = root.path().to_owned();
            v.buffer(&path, w, cx).unwrap();
            v.page = Page::File(path.clone());
            v.editor.open_file(&path, false, cx);
            v
        });
        ide = Some(entity.clone());
        gpui_component::Root::new(entity, w, cx)
    });
    let ide = ide.unwrap();
    cx.simulate_resize(size(px(850.), px(550.)));
    cx.run_until_parked();
    let toggle = |cx: &mut VisualTestContext| {
        let point = cx.debug_bounds("toggle-wrap").unwrap().center();
        cx.simulate_click(point, Modifiers::default());
        cx.run_until_parked();
    };
    let wrapped = cx.debug_bounds("read-0").unwrap();
    toggle(cx);
    let single = cx.debug_bounds("read-0").unwrap();
    assert!(wrapped.size.height > single.size.height);
    let start = cx.debug_bounds("prose").unwrap();
    cx.simulate_mouse_move(single.center(), None, Modifiers::default());
    cx.simulate_event(ScrollWheelEvent {
        position: single.center(),
        delta: ScrollDelta::Pixels(point(px(-100.), px(0.))),
        ..Default::default()
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("prose").unwrap().left() < start.left());
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            v.act(A::Editor(EditorAction::TogglePreview), w, cx)
        })
    });
    cx.run_until_parked();
    toggle(cx);
    let prefs: Preferences =
        serde_json::from_slice(&fs::read(root.path().join("preferences.json")).unwrap()).unwrap();
    assert!(prefs.behavior.soft_wrap);
    assert!(!prefs.behavior.wrap_markdown);
    cx.update(|_, cx| {
        let buffer = &ide.read(cx).editor.buffers[&path];
        assert!(!buffer.dirty());
        assert_eq!(buffer.input.read(cx).value().as_str(), source);
    });
}
