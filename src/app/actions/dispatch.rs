use super::*;
impl Ide {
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
                        v.connect(path, cx)
                    } else if (!v.ready || path != v.root) && v.save_all(w, cx) {
                        v.load(path, w, cx)
                    }
                    cx.notify()
                });
            }
        })
        .detach();
    }
    pub(crate) fn act(&mut self, a: IdeCommand, w: &mut Window, cx: &mut Cx) {
        if !self.ready && !matches!(a, IdeCommand::Project | IdeCommand::Quit) {
            return;
        }
        self.status.clear();
        self.editor.docs.dismiss(cx);
        self.vcs.menu = None;
        if self.picker.mode.take().is_some() && a != IdeCommand::Maximize {
            self.focus_page(w, cx)
        }
        use IdeCommand::*;
        if matches!(
            a,
            Panel(_)
                | Db
                | Terminal(ShellAction::Toggle)
                | Sessions(SessionAction::Split)
                | Reveal
                | Review
                | CycleFocus(_)
                | Git(GitAction::Toggle
                    | GitAction::Filter(_)
                    | GitAction::CommitFile
                    | GitAction::History(_))
        ) || self
            .zoom
            .is_some_and(|area| area != ui::layout::Area::Workspace)
            && matches!(
                a,
                Open(..)
                    | Usage(..)
                    | Sessions(SessionAction::Open(_))
                    | Sessions(SessionAction::New(_))
                    | Back
                    | Forward
                    | Close
                    | Sql(DatabaseAction::Open(_))
                    | Sql(DatabaseAction::Preview(_))
                    | Data(
                        SourceAction::Open(_)
                            | SourceAction::Folder(_)
                            | SourceAction::Preview(_)
                            | SourceAction::Console
                    )
                    | Git(GitAction::Diff(..) | GitAction::CompareFile(..))
            )
        {
            self.zoom = None;
        }
        match a {
            Maximize => self.toggle_maximized(w, cx),
            Preferences => self.options_open(w, cx),
            CycleFocus(reverse) => self.cycle_focus(reverse, w, cx),
            Find => w.dispatch_action(Box::new(gpui_component::input::Search), cx),

            Sessions(action) => action.perform(self, w, cx),
            Terminal(action) => action.perform(self, w, cx),
            Sql(action) => action.perform(self, w, cx),
            Data(action) => action.perform(self, w, cx),
            Git(action) => action.perform(self, w, cx),
            Project => self.prompt(false, w, cx),
            Usage(path, pos) => match self.buffer(&path, w, cx) {
                Ok(()) => {
                    let pos = to_editor(self.editor.buffers[&path].input.read(cx).text(), pos);
                    self.open(path, Some(pos), w, cx)
                }
                Err(e) => self.status = e.to_string(),
            },
            Pick(mode) => self.pick(mode, w, cx),
            Open(path, pos) => self.open(path, pos, w, cx),

            Toggle(p) => {
                self.files.index = self
                    .files
                    .entries
                    .iter()
                    .position(|(path, _, _)| *path == p)
                    .unwrap_or_default();
                w.focus(&self.files.focus);
                let opening = !self.files.dirs.remove(&p);
                if opening {
                    self.files.dirs.insert(p.clone());
                }
                self.refresh_folders(Some(p), opening, cx);
            }
            Reveal => {
                self.panel = crate::app::Panel::Files;
                w.focus(&self.files.focus);
                self.reveal(true)
            }
            Collapse => {
                let root_closed = !self.files.dirs.contains(&self.root);
                self.files.dirs = HashSet::from([self.root.clone()]);
                self.files.index = 0;
                self.files.scroll.scroll_to_item(0);
                w.focus(&self.files.focus);
                self.refresh_folders(root_closed.then(|| self.root.clone()), root_closed, cx);
            }
            Panel(p) => {
                self.panel = if p == self.panel {
                    crate::app::Panel::Hidden
                } else {
                    p
                };
                if self.panel == crate::app::Panel::Files {
                    w.focus(&self.files.focus)
                } else if self.panel == crate::app::Panel::Commit {
                    self.git_refresh(false, cx);
                    w.focus(&self.vcs.message.focus_handle(cx));
                } else {
                    // A removed input can still be the window's focused node.
                    // Give the mounted page ownership of the next keystroke.
                    self.focus_page(w, cx)
                }
                if self.panel == crate::app::Panel::Agents {
                    w.focus(&self.sidebar_focus);
                    self.scan_chats(cx)
                }
            }
            Back => self.navigate(true, w, cx),
            Forward => self.navigate(false, w, cx),
            Close => {
                if !self.save_all(w, cx) {
                    return;
                }
                let closed = self.page.clone();
                if let Page::File(ref path) = closed {
                    self.editor.buffers.remove(path);
                    self.settings.recent.retain(|p| p != path);
                }
                self.history.retain(|x| x.0 != closed);
                self.forward.clear();
                self.page = Page::Empty;
                self.navigate(true, w, cx);
                self.forward.clear();
                self.focus_page(w, cx)
            }
            Save => {
                self.save_all(w, cx);
            }
            CopyDraft(path) => {
                cx.write_to_clipboard(ClipboardItem::new_string(
                    self.editor.buffers[&path]
                        .input
                        .read(cx)
                        .value()
                        .to_string(),
                ));
                self.status = "Draft copied".into()
            }
            Reload(path) => self.reload_draft(&path, w, cx),
            Documentation => self.documentation(cx),
            Definition => self.definition(w, cx),
            FindUsages => self.usages(w, cx),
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
            Db => {
                self.console.visible = !self.console.visible;
                if self.console.visible {
                    w.focus(&self.console.focus)
                } else {
                    self.focus_page(w, cx)
                }
            }
        }
        cx.notify()
    }
}
