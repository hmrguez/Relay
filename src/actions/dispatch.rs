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
        self.docs.dismiss(cx);
        self.vcs.menu = None;
        if self.picker.take().is_some() && a != IdeCommand::Maximize {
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
                    let pos = to_editor(self.buffers[&path].input.read(cx).text(), pos);
                    self.open(path, Some(pos), w, cx)
                }
                Err(e) => self.status = e.to_string(),
            },
            Pick(mode) => self.pick(mode, w, cx),
            Open(path, pos) => self.open(path, pos, w, cx),

            Toggle(p) => {
                self.tree_index = self
                    .tree
                    .iter()
                    .position(|(path, _, _)| *path == p)
                    .unwrap_or_default();
                w.focus(&self.tree_focus);
                let opening = !self.dirs.remove(&p);
                if opening {
                    self.dirs.insert(p.clone());
                }
                self.refresh_folders(Some(p), opening, cx);
            }
            Reveal => {
                self.panel = crate::Panel::Files;
                w.focus(&self.tree_focus);
                self.reveal(true)
            }
            Collapse => {
                let root_closed = !self.dirs.contains(&self.root);
                self.dirs = HashSet::from([self.root.clone()]);
                self.tree_index = 0;
                self.tree_scroll.scroll_to_item(0);
                w.focus(&self.tree_focus);
                self.refresh_folders(root_closed.then(|| self.root.clone()), root_closed, cx);
            }
            Panel(p) => {
                self.panel = if p == self.panel {
                    crate::Panel::Hidden
                } else {
                    p
                };
                if self.panel == crate::Panel::Files {
                    w.focus(&self.tree_focus)
                } else if self.panel == crate::Panel::Commit {
                    self.git_refresh(false, cx);
                    w.focus(&self.vcs.message.focus_handle(cx));
                } else {
                    // A removed input can still be the window's focused node.
                    // Give the mounted page ownership of the next keystroke.
                    self.focus_page(w, cx)
                }
                if self.panel == crate::Panel::Agents {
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
                    self.buffers.remove(path);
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
                    self.buffers[&path].input.read(cx).value().to_string(),
                ));
                self.status = "Draft copied".into()
            }
            Reload(path) => {
                if let Ok(value) = project::read(&path) {
                    let b = self.buffers.get_mut(&path).unwrap();
                    b.original = value.clone();
                    b.stamp = stamp(&path);
                    b.dirty = false;
                    b.input.update(cx, |s, cx| s.set_value(value, w, cx))
                }
            }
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
                self.panel = crate::Panel::Commit;
                if matches!(self.page, Page::Agent(_)) {
                    self.split = true
                }
                self.visit(Page::Review, cx);
                self.git_refresh(true, cx);
                self.focus_page(w, cx)
            }
            Db => {
                self.show_db = !self.show_db;
                if self.show_db {
                    w.focus(&self.data_focus)
                } else {
                    self.focus_page(w, cx)
                }
            }
        }
        cx.notify()
    }
}
