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
        let prefs = cx.global::<Preferences>().behavior;
        if review && self.panel == Panel::Commit {
            self.vcs.queues[2] = Default::default();
        }
        let range = self.vcs.queues[2].range.clone().filter(|r| {
            matches!(r, git::review::Range::Working(_))
                && prefs.range_enabled(r)
                && self.vcs.queues[2].ready
        });
        let watch = prefs.groups(false) && self.vcs.queues[0].ready;
        let task = cx.background_executor().spawn(async move {
            let repo = git::status(&root);
            let stamp = repo
                .as_ref()
                .ok()
                .filter(|_| watch)
                .map(|r| git::review::Stamp::read(&root, &r.changes));
            let log = (load && repo.is_ok()).then(|| git::log(&root, &f));
            let other = range.as_ref().map(|r| r.stamp(&root).ok());
            (repo, log, stamp, range, other)
        });
        cx.spawn(async move |weak, cx| {
            let (repo, log, stamp, range, other) = task.await;
            let _ = weak.update(cx, |v, cx| {
                if v.load_id != id || v.vcs.version != version {
                    return;
                }
                let g = &mut v.vcs;
                g.error.clear();
                match repo {
                    Ok(repo) => {
                        g.checked
                            .retain(|p, _| repo.changes.iter().any(|c| &c.path == p));
                        v.branch = repo.branch.clone();
                        g.repo = repo;
                        g.branch_rows.take();
                    }
                    Err(e) => g.error = e.to_string(),
                }
                if let Some(log) = log {
                    let selected = g.current().map(|r| r.hash.clone());
                    g.log = log.unwrap_or_else(|e| {
                        g.error = e.to_string();
                        vec![]
                    });
                    g.commit_rows = Default::default();
                    g.selected = selected.and_then(|h| g.log.iter().position(|r| r.hash == h));
                    if g.selected.is_none() {
                        g.files.clear();
                        g.details += 1;
                    }
                }
                let prefs = cx.global::<Preferences>().behavior;
                if let Some(other) = other
                    && g.queues[2].range == range
                    && g.queues[2].local != other
                {
                    g.queues[2].stale = true;
                }
                let history = g.queues[2].active;
                let q = &mut g.queues[0];
                if review && !prefs.group_remember {
                    q.active = false
                }
                if watch && q.ready && q.local != stamp {
                    q.stale = true
                }
                if v.panel == Panel::Commit
                    && !history
                    && prefs.groups(false)
                    && (q.active
                        || (prefs.group_remember
                            && v.settings.review_groups[0]
                            && !q.ready
                            && q.message.is_empty()))
                {
                    q.active = true;
                    if review || (!q.ready && q.message.is_empty()) {
                        v.index_groups(0, cx)
                    }
                    cx.notify();
                    return;
                }
                if review && v.panel == Panel::Commit {
                    g.revision = None;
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
        self.vcs.queues[0].active = false;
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
        let source = if preserve
            && cx
                .global::<Preferences>()
                .behavior
                .groups(matches!(hash, Some(git::Revision::Pull(_))))
        {
            self.vcs.diff.comparison.clone()
        } else {
            None
        };
        self.request_diff(path, hash, preserve, source, None, cx)
    }
    pub(super) fn request_diff(
        &mut self,
        path: String,
        hash: Option<git::Revision>,
        preserve: bool,
        source: Option<Arc<crate::review::Comparison>>,
        target: Option<pulls::Target>,
        cx: &mut Cx,
    ) {
        if !preserve {
            if source.is_none()
                || !matches!(
                    hash,
                    Some(git::Revision::Against(_) | git::Revision::Commit(_))
                )
            {
                self.vcs.queues[2] = Default::default();
            }
            self.vcs.line_target = None;
        }
        self.vcs.revision = hash.clone();
        self.vcs.diff_id += 1;
        let id = (self.load_id, self.vcs.diff_id);
        let root = self.root.clone();
        let p = path.clone();
        if !preserve {
            self.vcs.diff = Arc::new(Diff {
                loading: true,
                ..Diff::for_path(&path, hash.as_ref())
            });
        }
        let theme = Theme::global(cx).highlight_theme.clone();
        let task = cx.background_executor().spawn(async move {
            if let Some(source) = source {
                git::render(Diff::for_path(&path, hash.as_ref()), source, &theme)
            } else {
                git::diff(&root, &path, hash.as_ref(), &theme)
            }
        });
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
                    v.vcs.horizontal.reset();
                }
                v.vcs.diff = Arc::new(d);
                if !preserve {
                    v.vcs.finish_jump(target);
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
