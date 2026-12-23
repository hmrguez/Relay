use super::{Ide, IdeAction, Kind, Preferences, Settings, Source, SourceAction};
use gpui::{AppContext, Modifiers, TestAppContext, px, size};

#[gpui::test]
fn edit_keeps_saved_password_private_and_clear_is_cancelable(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        let mut prefs = Preferences::default();
        prefs.reduce_motion = true;
        cx.set_global(prefs);
    });
    let root = tempfile::tempdir().unwrap();
    let mut entity = None;
    let (_, cx) = cx.add_window_view(|w, cx| {
        let ide = cx.new(|cx| {
            let mut v = Ide::new(root.path().to_owned(), w, cx);
            v.load_id += 1;
            v.ready = true;
            let mut s = Source::blank(Kind::Postgres);
            s.credential_id = Some("test".into());
            assert!(v.save_source(0, &s).unwrap().is_none());
            v.settings = Settings::load(root.path());
            assert_eq!(v.settings.sources[0].saved_account(), s.saved_account());
            SourceAction::Form(Kind::Postgres, Some(0)).perform(&mut v, w, cx);
            v
        });
        entity = Some(ide.clone());
        gpui_component::Root::new(ide, w, cx)
    });
    let ide = entity.unwrap();
    cx.simulate_resize(size(px(800.), px(540.)));
    cx.run_until_parked();
    cx.update(|_, cx| {
        let form = ide.read(cx).data.form.as_ref().unwrap();
        assert_eq!(form.credential_id.as_deref(), Some("test"));
        assert!(form.fields[6].read(cx).value().is_empty());
    });
    let button = cx.debug_bounds("clear-password").unwrap().center();
    cx.simulate_mouse_move(button, None, Modifiers::default());
    cx.run_until_parked();
    cx.simulate_click(button, Modifiers::default());
    cx.run_until_parked();
    cx.update(|_, cx| {
        let v = ide.read(cx);
        assert!(
            v.data.form.as_ref().unwrap().credential_id.is_none(),
            "Clear password at {button:?}"
        );
        assert_eq!(v.settings.sources[0].credential_id.as_deref(), Some("test"));
    });
    cx.simulate_keystrokes("escape");
    cx.update(|_, cx| {
        ide.update(cx, |v, _| {
            assert!(v.data.form.is_none());
            let mut s = v.settings.sources[0].clone();
            let account = s.saved_account().unwrap();
            s.credential_id = None;
            v.settings.load_error = Some("settings unavailable".into());
            assert!(v.save_source(0, &s).is_err());
            assert_eq!(v.settings.sources[0].credential_id.as_deref(), Some("test"));
            v.settings.load_error = None;
            assert_eq!(v.save_source(0, &s).unwrap(), Some(account));
            assert!(
                Settings::load(root.path()).sources[0]
                    .credential_id
                    .is_none()
            );
        })
    });
}
