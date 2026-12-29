use super::*;
pub(super) struct ShellTab {
    pub(super) results: Option<runs::results::TestResults>,
    pub(super) term: Entity<Terminal>,
    pub(super) run: Option<project::RunConfig>,
}
impl ShellTab {
    pub(super) fn test_results(&self, cx: &App) -> Option<&runs::results::TestResults> {
        self.results
            .as_ref()
            .filter(|_| cx.global::<Preferences>().behavior.test_results)
    }
}

pub(super) struct Shells {
    pub(super) tabs: Vec<ShellTab>,
    pub(super) scripts: Vec<project::RunConfig>,
    pub(super) scroll: ScrollHandle,
    pub(super) selected: usize,
    pub(super) visible: bool,
    pub(super) focus: FocusHandle,
}
impl Shells {
    pub(super) fn new(cx: &App) -> Self {
        Self {
            tabs: vec![],
            scripts: vec![],
            scroll: ScrollHandle::new(),
            selected: 0,
            visible: false,
            focus: cx.focus_handle(),
        }
    }

    pub(super) fn reset(&mut self) {
        self.tabs.clear();
        self.scripts.clear();
        self.scroll = ScrollHandle::new();
        self.selected = 0;
        self.visible = false;
    }
}
impl Ide {
    pub(super) fn new_shell(&mut self, focus: bool, w: &mut Window, cx: &mut Cx) {
        let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".into());
        let args = if cx.global::<Preferences>().behavior.login_shell {
            vec!["-l".into()]
        } else {
            vec![]
        };
        match Terminal::spawn(&self.root, &shell, &args, cx) {
            Ok(term) => {
                self.shells.selected = self.shells.tabs.len();
                self.vcs.visible = false;
                self.shells.visible = true;
                if focus {
                    w.focus(&term.read(cx).focus)
                }
                self.shells.tabs.push(ShellTab {
                    term,
                    run: None,
                    results: None,
                });
                self.shells.scroll.scroll_to_item(self.shells.selected);
            }
            Err(e) => self.status = e.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Ide, Page, Preferences, ShellTab, Terminal};
    use gpui::{AppContext, TestAppContext};

    #[gpui::test]
    fn close_shortcut_follows_terminal_focus(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_component::init(cx);
            let mut prefs = Preferences::default();
            prefs.reduce_motion = true;
            cx.set_global(prefs);
        });
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("sample.txt");
        std::fs::write(&path, "keep open").unwrap();
        let mut entity = None;
        let (_, cx) = cx.add_window_view(|w, cx| {
            let ide = cx.new(|cx| {
                let mut v = Ide::new(root.path().to_owned(), w, cx);
                v.load_id += 1;
                v.ready = true;
                v.buffer(&path, w, cx).unwrap();
                v.page = Page::File(path.clone());
                let term = Terminal::spawn(root.path(), "/bin/cat", &[], cx).unwrap();
                v.shells.tabs.push(ShellTab {
                    term,
                    run: None,
                    results: None,
                });
                v
            });
            entity = Some(ide.clone());
            gpui_component::Root::new(ide, w, cx)
        });
        let ide = entity.unwrap();
        cx.simulate_keystrokes("cmd-7");
        cx.run_until_parked();
        cx.update(|w, cx| {
            let v = ide.read(cx);
            assert!(v.shells.visible && v.shells.tabs[0].term.read(cx).focus.is_focused(w));
        });
        cx.simulate_keystrokes("cmd-w");
        cx.update(|w, cx| {
            let v = ide.read(cx);
            assert!(!v.shells.visible);
            assert_eq!(v.shells.tabs.len(), 1);
            assert!(v.page == Page::File(path));
            assert!(v.page_handle(cx).is_focused(w));
        });

        cx.simulate_keystrokes("cmd-7");
        cx.update(|w, cx| ide.read(cx).focus_page(w, cx));
        cx.simulate_keystrokes("cmd-w");
        cx.update(|_, cx| {
            let v = ide.read(cx);
            assert!(v.shells.visible);
            assert!(v.page == Page::Empty);
        });
    }
}
