use super::{
    Cx, DatabaseAction, EditorAction, ExplorerAction, GitAction, Ide, IdeAction, IdeCommand, Panel,
    SessionAction, ShellAction, SourceAction,
};
use crate::app::{Page, Picker, Preferences as Prefs, ui};
use gpui::{Focusable, PathPromptOptions, Window};
use ui::layout::Area;

impl IdeCommand {
    /// Navigation can stay maximized when the target is already visible.
    fn restores_layout(&self, area: Area) -> bool {
        use IdeCommand::*;
        match self {
            Panel(_)
            | Sql(DatabaseAction::Toggle)
            | Terminal(ShellAction::Toggle)
            | Sessions(SessionAction::Split)
            | Explorer(ExplorerAction::Reveal)
            | Review
            | CycleFocus(_)
            | Git(
                GitAction::Toggle
                | GitAction::Filter(_)
                | GitAction::ReviewRange(_)
                | GitAction::CommitFile
                | GitAction::History(_),
            ) => true,
            Editor(EditorAction::Open(..) | EditorAction::Usage(..) | EditorAction::Close)
            | Sessions(SessionAction::Open(_))
            | Sessions(SessionAction::NewDefault)
            | Sessions(SessionAction::New(_))
            | Back
            | Forward
            | Sql(DatabaseAction::Open(_))
            | Sql(
                DatabaseAction::Preview(_)
                | DatabaseAction::OpenConsole(_)
                | DatabaseAction::OpenTable(..),
            )
            | Data(SourceAction::Open(_) | SourceAction::Folder(_) | SourceAction::Console)
            | Git(GitAction::Diff(..) | GitAction::CompareFile(..) | GitAction::Pull(_)) => {
                area != Area::Workspace
            }
            _ => false,
        }
    }
}
impl Ide {
    pub(crate) fn act(&mut self, a: IdeCommand, w: &mut Window, cx: &mut Cx) {
        if !self.ready
            && !matches!(
                a,
                IdeCommand::Project | IdeCommand::Quit | IdeCommand::CheckUpdates
            )
        {
            return;
        }
        self.status.clear();
        self.editor.docs.dismiss(cx);
        self.vcs.menu = None;
        if self.picker.mode.take().is_some() && a != IdeCommand::Maximize {
            self.focus_page(w, cx)
        }
        use IdeCommand::*;

        let a = match a {
            Pick(Picker::Agents) => IdeCommand::new_session(cx.global::<Prefs>()),
            other => other,
        };
        if self.zoom.is_some_and(|area| a.restores_layout(area)) {
            self.zoom = None;
        }
        match a {
            Maximize => self.toggle_maximized(w, cx),
            CheckUpdates => {
                #[cfg(target_os = "macos")]
                unsafe {
                    crate::app::startup::relay_check_updates()
                }
            }
            Preferences => self.options_open(w, cx),
            ToggleWrap => self.toggle_wrap(w, cx),
            CycleFocus(reverse) => self.cycle_focus(reverse, w, cx),

            Editor(action) => action.perform(self, w, cx),
            Explorer(action) => action.perform(self, w, cx),
            Sessions(action) => action.perform(self, w, cx),
            Run(action) => action.perform(self, w, cx),
            Terminal(action) => action.perform(self, w, cx),
            Sql(action) => action.perform(self, w, cx),
            Data(action) => action.perform(self, w, cx),
            Git(action) => action.perform(self, w, cx),
            Project => self.prompt(false, w, cx),
            Pick(mode) => self.pick(mode, w, cx),
            Panel(panel) => self.toggle_panel(panel, w, cx),
            Back => self.navigate(true, w, cx),
            Forward => self.navigate(false, w, cx),
            Refresh => self.refresh(cx),
            Quit => {
                if self.save_all(w, cx) {
                    cx.quit()
                }
            }
            Review => {
                if !self.save_all(w, cx) {
                    return;
                }
                self.panel = crate::app::Panel::Commit;
                if matches!(self.page, Page::Agent(_)) {
                    self.sessions.split = true
                }
                self.visit(Page::Review, cx);
                self.git_refresh(true, cx);
                self.focus_page(w, cx)
            }
        }
        cx.notify()
    }

    fn toggle_panel(&mut self, p: Panel, w: &mut Window, cx: &mut Cx) {
        self.panel = if p == self.panel { Panel::Hidden } else { p };
        if self.panel == Panel::Pulls {
            self.open_pulls(w, cx)
        } else if self.panel == Panel::Files {
            w.focus(&self.files.focus)
        } else if self.panel == Panel::Commit {
            self.git_refresh(false, cx);
            w.focus(&self.vcs.message.focus_handle(cx));
        } else {
            // A removed input can still be the window's focused node.
            // Give the mounted page ownership of the next keystroke.
            self.focus_page(w, cx)
        }
        if self.panel == Panel::Agents {
            w.focus(&self.sidebar_focus);
            self.scan_chats(cx)
        }
    }
    pub(super) fn prompt(&mut self, db: bool, w: &mut Window, cx: &mut Cx) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: db,
            directories: !db,
            multiple: false,
            prompt: Some(if db { "Connect SQLite" } else { "Open Project" }.into()),
        });
        cx.spawn_in(w, async move |weak, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = weak.update_in(cx, |v, w, cx| {
                    if db {
                        v.connect(path, w, cx);
                        v.focus_page(w, cx)
                    } else if (!v.ready || path != v.root) && v.save_all(w, cx) {
                        v.load(path, w, cx)
                    }
                    cx.notify()
                });
            }
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::{Area, EditorAction, ExplorerAction, IdeCommand};
    #[test]
    fn navigation_restores_only_if_the_workspace_is_hidden() {
        let open = IdeCommand::Editor(EditorAction::Open("test.ts".into(), None));
        assert!(open.restores_layout(Area::Sidebar));
        assert!(!open.restores_layout(Area::Workspace));
        assert!(IdeCommand::Explorer(ExplorerAction::Reveal).restores_layout(Area::Workspace));
        assert!(!IdeCommand::Editor(EditorAction::Save).restores_layout(Area::Workspace));
    }
}
