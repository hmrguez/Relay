use super::*;
use gpui_component::Root;
pub fn run() {
    let mut paths =
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).collect::<Vec<_>>();
    paths.extend([
        utils::home().join(".local/bin"),
        "/opt/homebrew/bin".into(),
        "/usr/local/bin".into(),
        utils::home().join(".bun/bin"),
        utils::home().join(".cargo/bin"),
    ]);
    // Initialize the environment before GPUI creates any worker threads.
    unsafe { std::env::set_var("PATH", std::env::join_paths(paths).unwrap()) }
    let root = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
        .or_else(|| {
            fs::read_to_string(utils::config().join("last"))
                .ok()
                .map(PathBuf::from)
                .filter(|p| p.is_dir())
        })
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")))
        .canonicalize()
        .unwrap_or_else(|_| utils::home());
    Application::new().with_assets(ui::Assets).run(move |cx| {
        // GPUI caches font lookups, including misses, for the life of the app.
        if let Err(error) = palette::register_code_fonts(cx.text_system()) {
            eprintln!("Could not load bundled JetBrains Mono: {error}");
        }
        gpui_component::init(cx);
        #[cfg(target_os = "macos")]
        unsafe {
            relay_install_reopen()
        };
        language::register_syntax();
        let prefs = Preferences::load();
        cx.set_global(prefs.behavior.terminal_style());
        cx.set_global(prefs);
        cx.global::<Preferences>().clone().apply(cx);
        actions::menu::install(cx);
        // AppKit can reenter GPUI's key-window handler during saved-window
        // restoration. Activate first and open our single window on a later tick.
        cx.activate(true);
        cx.spawn(async move |cx| {
            Timer::after(Duration::from_millis(200)).await;
            let _ = cx.update(move |cx| {
                let screen = cx.primary_display().unwrap().bounds().size;
                let size = size(
                    screen.width.min(px(1280.)),
                    (screen.height - px(65.)).min(px(1329.)),
                );
                cx.open_window(
                    WindowOptions {
                        titlebar: Some(TitlebarOptions {
                            title: Some("Relay".into()),
                            appears_transparent: true,
                            traffic_light_position: Some(point(px(14.), px(15.))),
                        }),
                        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                            None, size, cx,
                        ))),
                        window_min_size: Some(gpui::size(px(800.), px(540.))),
                        ..Default::default()
                    },
                    move |w, cx| {
                        let ide = cx.new(|cx| Ide::new(root, w, cx));
                        cx.new(|cx| Root::new(ide, w, cx))
                    },
                )
                .unwrap();
                #[cfg(target_os = "macos")]
                unsafe {
                    relay_start_updates(cx.global::<Preferences>().behavior.automatic_updates);
                }
                cx.on_window_closed(|cx| cx.quit()).detach();
            });
        })
        .detach();
    })
}

#[cfg(target_os = "macos")]
unsafe extern "C" {
    fn relay_install_reopen();
    fn relay_start_updates(automatic: bool);
    pub(super) fn relay_check_updates();
    pub(super) fn relay_automatic_updates(enabled: bool);
    pub(super) fn relay_refresh_pointer(command: bool);
    #[cfg(test)]
    fn relay_test_reopen() -> i32;
}
#[cfg(all(test, target_os = "macos"))]
#[::core::prelude::v1::test]
fn dock_raises_background_window() {
    unsafe {
        relay_install_reopen();
        assert_eq!(
            relay_test_reopen(),
            1,
            "Dock reopen must activate Relay and raise its visible window"
        );
    }
}
