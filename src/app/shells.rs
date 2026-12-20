use super::*;
pub(super) struct ShellTab {
    pub(super) term: Entity<Terminal>,
    pub(super) run: Option<project::RunConfig>,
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
        match Terminal::spawn(&self.root, &shell, &["-l".into()], cx) {
            Ok(term) => {
                self.shells.selected = self.shells.tabs.len();
                self.vcs.visible = false;
                self.shells.visible = true;
                if focus {
                    w.focus(&term.read(cx).focus)
                }
                self.shells.tabs.push(ShellTab { term, run: None });
                self.shells.scroll.scroll_to_item(self.shells.selected);
            }
            Err(e) => self.status = e.to_string(),
        }
    }
}
