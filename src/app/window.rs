use super::*;
impl Ide {
    pub(super) fn new(root: PathBuf, w: &mut Window, cx: &mut Cx) -> Self {
        let focus = cx.focus_handle();
        w.focus(&focus);

        let mut v = Self {
            root: root.clone(),
            settings: Settings::default(),
            options: preferences::Options::new(w, cx),
            dialog: None,
            branch: String::new(),
            focus,
            panel: Panel::Files,
            toolbar_focus: cx.focus_handle(),
            sidebar_focus: cx.focus_handle(),
            workspace_focus: cx.focus_handle(),
            page: Page::Empty,
            history: vec![],
            forward: vec![],
            status_since: None,
            exits: Default::default(),
            zoom: None,
            last_area: ui::layout::Area::Workspace,
            split_focus: cx.focus_handle(),
            drag: None,

            files: files::FileTree::new(cx),
            editor: editor::Editor::new(),
            sessions: Default::default(),
            shells: shells::Shells::new(cx),
            console: connections::Console::new(w, cx),
            picker: picker::PickerState::new(w, cx),
            data: Default::default(),
            vcs: vcs::Vcs::new(w, cx),
            status: String::new(),
            last_shift: None,
            command_held: false,
            shift: false,
            load_id: 0,
            ready: false,
        };
        // The Root and Input keymaps dispatch before Div key-down listeners.
        // Route Relay bindings and modal Tab first, even between focus changes.
        let weak = cx.weak_entity();
        let window = w.window_handle();
        cx.intercept_keystrokes(move |event, w, cx| {
            if w.window_handle() == window {
                let _ = weak.update(cx, |v, cx| v.keys(&event.keystroke, w, cx));
            }
        })
        .detach();
        v.load(root, w, cx);
        let weak = cx.weak_entity();
        w.on_window_should_close(cx, move |w, cx| {
            weak.update(cx, |v, cx| v.save_all(w, cx)).unwrap_or(true)
        });
        // Switching apps can leave the editor as the window's focused input.
        cx.observe_window_activation(w, |v, w, cx| {
            if !w.is_window_active() {
                v.save_buffers(editor::SaveTrigger::WindowInactive, w, cx);
            } else if (v.vcs.queues[0].ready || v.vcs.queues[2].local.is_some())
                && v.panel == Panel::Commit
                && !v.vcs.busy
            {
                v.git_refresh(false, cx);
            }
        })
        .detach();
        cx.spawn_in(w, async move |weak, cx| {
            let mut refresh_ticks = 0;
            let mut reload_ticks = 0;
            loop {
                Timer::after(Duration::from_millis(200)).await;

                if weak
                    .update_in(cx, |v, w, cx| {
                        let prefs = cx.global::<Preferences>().behavior;
                        refresh_ticks = (refresh_ticks + 1) % (5 * prefs.refresh_seconds);
                        reload_ticks = (reload_ticks + 1) % (5 * prefs.reload_seconds);
                        v.diagnostics(cx);
                        if v.vcs.queues.iter().any(|q| q.job.is_some()) {
                            cx.notify();
                        }
                        v.refresh_claude(w, cx);
                        if w.is_window_active() {
                            v.highlight_jsx(cx);
                            v.mark_viewed(cx);
                        }
                        if refresh_ticks % 2 == 0 {
                            v.refresh_transcript(cx);
                        }
                        v.save_buffers(editor::SaveTrigger::Idle(Instant::now()), w, cx);
                        if let Some((message, started)) = &v.status_since
                            && message == &v.status
                            && started.elapsed() > Duration::from_secs(prefs.status_seconds.into())
                            && v.ready
                            && !v.vcs.busy
                            && v.picker.mode.is_none()
                        {
                            v.status.clear();
                            cx.notify();
                        }
                        if reload_ticks == 0 {
                            v.reload_clean(w, cx)
                        }
                        if refresh_ticks == 0 && v.ready && w.is_window_active() {
                            v.files.entries = v.project_tree(cx);
                            if (v.panel == Panel::Commit || v.vcs.visible) && !v.vcs.busy {
                                v.git_refresh(false, cx)
                            }
                            if v.panel == Panel::Agents
                                || v.sessions.chats.iter().any(|c| {
                                    c.pending
                                        && cx.global::<Preferences>().agent_enabled(c.info.agent)
                                })
                            {
                                v.scan_chats(cx)
                            }
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        v
    }
}
