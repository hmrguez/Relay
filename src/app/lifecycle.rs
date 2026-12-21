use super::*;
impl Ide {
    pub(super) fn load(&mut self, root: PathBuf, w: &mut Window, cx: &mut Cx) {
        self.dialog = None;
        self.exits = Default::default();
        self.zoom = None;
        self.last_area = ui::layout::Area::Workspace;
        self.editor.docs.dismiss(cx);
        self.load_id += 1;
        self.root = root;
        w.set_window_title(&format!("{} — Relay", name(&self.root)));
        self.picker.search_id += 1;
        self.settings = Settings::load(&self.root);
        self.panel = Panel::Files;
        self.branch.clear();
        self.picker.branches = Default::default();
        self.picker.mode = None;
        self.data = Default::default();

        self.sessions = Default::default();
        self.shells.reset();
        self.editor.reset();
        self.console.reset(w, cx);
        self.page = Page::Empty;
        self.history.clear();
        self.forward.clear();
        self.status_since = None;
        self.vcs = vcs::Vcs::new(w, cx);

        self.files
            .reset(&self.root, cx.global::<Preferences>().behavior.expand_src);
        self.ready = false;
        self.status = format!("Opening {}…", name(&self.root));
        w.focus(&self.focus);
        // Finder launches may wait for consent to read Documents. Keep the
        // window and folder picker responsive while macOS handles that request.
        let root = self.root.clone();
        let id = self.load_id;
        let probe = cx
            .background_executor()
            .spawn(async move { fs::read_dir(root).map(drop) });
        cx.spawn_in(w, async move |weak, cx| {
            let result = probe.await;
            let _ = weak.update_in(cx, |v, w, cx| {
                if v.load_id != id {
                    return;
                }
                match result {
                    Ok(()) => v.start_project(w, cx),
                    Err(e) => v.status = format!("Could not open {} · {e}", name(&v.root)),
                }
                cx.notify()
            });
        })
        .detach()
    }
    fn start_project(&mut self, w: &mut Window, cx: &mut Cx) {
        self.ready = true;
        self.shells.scripts = project::scripts(&self.root);
        if cx.global::<Preferences>().open_shell {
            self.new_shell(false, w, cx);
        }
        self.status.clear();
        self.refresh(cx);

        w.focus(&self.workspace_focus);
        let path = self.settings.recent.iter().find(|p| p.is_file()).cloned();
        if cx.global::<Preferences>().behavior.restore_file
            && let Some(path) = path
        {
            self.open(path, None, w, cx)
        } else {
            self.panel = Panel::Agents;
        }
        self.persist();
    }
    pub(super) fn persist(&mut self) {
        if !self.ready {
            return;
        }
        if let Err(e) = self.settings.save(&self.root) {
            self.status = e.to_string()
        }
    }
    pub(super) fn refresh(&mut self, cx: &mut Cx) {
        self.files.refresh = None;
        self.files.entries = project::tree(&self.root, &self.files.dirs);
        self.scan_chats(cx);
        let id = self.load_id;
        let root = self.root.clone();
        let task = cx
            .background_executor()
            .spawn(async move { (git::current_branch(&root), project::index(&root)) });
        cx.spawn(async move |weak, cx| {
            let (branch, files) = task.await;
            let _ = weak.update(cx, |v, cx| {
                if v.load_id == id {
                    v.branch = branch;
                    v.files.paths = Arc::new(files);
                    v.picker.cached.take();
                    cx.notify()
                }
            });
        })
        .detach()
    }
}
