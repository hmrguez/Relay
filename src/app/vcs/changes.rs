use super::*;
impl Ide {
    pub(super) fn git_file(&self) -> Option<String> {
        if let Page::File(p) = &self.page {
            Some(p.strip_prefix(&self.root).ok()?.to_str()?.into())
        } else {
            None
        }
    }
    pub fn git_refresh(&mut self, review: bool, cx: &mut Cx) {
        let root = self.root.clone();
        let id = self.load_id;
        self.vcs.version += 1;
        let version = self.vcs.version;
        let f = self.vcs.filter.clone();
        let load = self.vcs.visible || self.picker.mode == Some(Picker::Messages);
        let task = cx.background_executor().spawn(async move {
            let repo = git::status(&root);
            let log = (load && repo.is_ok()).then(|| git::log(&root, &f));
            (repo, log)
        });
        cx.spawn(async move |weak, cx| {
            let (repo, log) = task.await;
            let _ = weak.update(cx, |v, cx| {
                if v.load_id != id || v.vcs.version != version {
                    return;
                }
                let g = &mut v.vcs;
                g.error.clear();
                match repo {
                    Ok(repo) => {
                        if !g.checked.is_empty() {
                            let paths: HashSet<_> = repo.changes.iter().map(|c| &c.path).collect();
                            g.checked.retain(|p| paths.contains(p));
                        }
                        g.indexes.changes.take();
                        g.indexes.branches.take();
                        v.branch = repo.branch.clone();
                        v.picker.branches.invalidate();
                        g.repo = repo;
                    }
                    Err(e) => g.error = e.to_string(),
                }
                if let Some(log) = log {
                    let selected = g.current().map(|r| r.hash.clone());
                    g.rows.take();
                    g.log = log.unwrap_or_else(|e| {
                        g.error = e.to_string();
                        vec![]
                    });
                    g.selected = selected.and_then(|h| g.log.iter().position(|r| r.hash == h));
                    if g.selected.is_none() {
                        g.indexes.files.take();
                        g.files.clear();
                        g.details += 1;
                    }
                }
                if review {
                    if let Some(c) = g.repo.changes.first().cloned() {
                        v.show_diff(c.path, None, cx)
                    } else {
                        g.diff_id += 1;
                        g.diff = Arc::new(Diff {
                            message: if g.error.is_empty() {
                                "No changes".into()
                            } else {
                                g.error.clone()
                            },
                            ..Default::default()
                        });
                    }
                }
                cx.notify()
            });
        })
        .detach()
    }
    pub(crate) fn refresh_diff_colors(&mut self, cx: &mut Cx) {
        if !self.vcs.diff.path.is_empty() {
            self.load_diff(
                self.vcs.diff.path.clone(),
                self.vcs.revision.clone(),
                true,
                cx,
            )
        }
    }
    pub(super) fn show_diff(&mut self, path: String, hash: Option<String>, cx: &mut Cx) {
        self.visit(Page::Review, cx);
        self.load_diff(path, hash.map(git::Revision::Commit), false, cx)
    }
    pub(super) fn load_diff(
        &mut self,
        path: String,
        hash: Option<git::Revision>,
        preserve: bool,
        cx: &mut Cx,
    ) {
        self.vcs.revision = hash.clone();
        self.vcs.diff_id += 1;
        let id = (self.load_id, self.vcs.diff_id);
        let root = self.root.clone();
        let p = path.clone();
        if !preserve {
            self.vcs.diff = Arc::new(Diff {
                path: p.clone(),
                message: "Reading changes…".into(),
                ..Default::default()
            });
        }
        let theme = Theme::global(cx).highlight_theme.clone();
        let task = cx
            .background_executor()
            .spawn(async move { git::diff(&root, &path, hash.as_ref(), &theme) });
        cx.spawn(async move |weak, cx| {
            let result = task.await;
            let _ = weak.update(cx, |v, cx| {
                if id != (v.load_id, v.vcs.diff_id) {
                    return;
                }
                let d = result.unwrap_or_else(|e| Diff {
                    path: p,
                    message: e.to_string(),
                    ..Default::default()
                });
                if !preserve {
                    v.vcs.scroll = Default::default();
                    v.vcs.hunk = 0;
                    v.vcs.x = 0.;
                }
                v.vcs.diff = Arc::new(d);
                if !preserve {
                    v.vcs.scroll_hunk();
                } else {
                    v.vcs.hunk = v.vcs.hunk.min(v.vcs.diff.hunks.len().saturating_sub(1))
                }
                cx.notify()
            });
        })
        .detach()
    }
    pub(super) fn select_commit(&mut self, i: usize, cx: &mut Cx) {
        let Some(row) = self.vcs.log.get(i) else {
            return;
        };
        let h = row.hash.clone();
        let root = self.root.clone();
        self.vcs.selected = Some(i);
        self.vcs.indexes.files.take();
        self.vcs.files.clear();
        self.vcs.details += 1;
        let id = (self.load_id, self.vcs.details);
        let task = cx
            .background_executor()
            .spawn(async move { git::files(&root, &h) });
        cx.spawn(async move |weak, cx| {
            let result = task.await;
            let _ = weak.update(cx, |v, cx| {
                if id == (v.load_id, v.vcs.details) {
                    v.vcs.indexes.files.take();
                    v.vcs.files = result.unwrap_or_else(|e| {
                        v.status = e.to_string();
                        vec![]
                    });
                    cx.notify()
                }
            });
        })
        .detach()
    }
}
