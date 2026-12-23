use super::*;
impl Ide {
    pub(in crate::app::vcs) fn review_range(
        &mut self,
        range: git::review::Range,
        w: &mut Window,
        cx: &mut Cx,
    ) {
        if !cx.global::<Preferences>().behavior.range_enabled(&range)
            || self.vcs.pulls.editor.is_some()
        {
            return;
        }
        self.vcs.queues[0].active = false;
        self.vcs.queues[2] = Queue::default();
        self.vcs.queues[2].range = Some(range);
        self.vcs.queues[2].active = true;
        self.panel = Panel::Commit;
        self.visit(Page::Review, cx);
        self.vcs.diff_id += 1;
        self.vcs.diff = Arc::new(Diff {
            message: "Select a change to review".into(),
            ..Default::default()
        });
        self.vcs.revision = None;
        self.index_groups(2, cx);
        self.focus_page(w, cx);
    }

    pub(in crate::app) fn index_groups(&mut self, i: usize, cx: &mut Cx) {
        let prefs = cx.global::<Preferences>().behavior;
        if !prefs.available(i, &self.vcs.queues[i]) || self.vcs.queues[i].job.is_some() {
            return;
        }
        let entries = if i == 1 {
            let Some(entries) = self.vcs.pulls.group_sources() else {
                return;
            };
            Some(entries)
        } else {
            None
        };
        // Keep the first ordinary diff usable while a remembered local queue loads.
        if i == 0
            && self.page == Page::Review
            && !self.vcs.queues[0].ready
            && let Some(file) = self.vcs.repo.changes.first()
            && (self.vcs.revision.is_some()
                || !self
                    .vcs
                    .repo
                    .changes
                    .iter()
                    .any(|f| f.path == self.vcs.diff.path))
        {
            self.load_diff(file.path.clone(), None, false, cx)
        }
        let load = self.load_id;
        let diff_id = self.vcs.diff_id;
        let root = self.root.clone();
        let job = Arc::new(Job::default());
        let q = &mut self.vcs.queues[i];
        q.message.clear();
        q.job = Some(job.clone());
        let range = q.range.clone();
        let worker = job.clone();
        let task = cx.background_executor().spawn(async move {
            if let Some(range) = range {
                return worker
                    .range(&root, &range, prefs.rules(), prefs.budget())
                    .map(|(snap, pin)| (snap, Some(pin)));
            }
            match entries {
                Some(entries) => worker.pull(&root, entries, prefs.rules(), prefs.budget()),
                None => worker.local(&root, prefs.rules(), prefs.budget()),
            }
            .map(|snap| (snap, None))
        });
        cx.spawn(async move |weak, cx| {
            let result = task.await;
            let _ = weak.update(cx, |v, cx| {
                let prefs = cx.global::<Preferences>().behavior;
                let q = &mut v.vcs.queues[i];
                if load != v.load_id
                    || !prefs.available(i, q)
                    || !q.job.as_ref().is_some_and(|j| Arc::ptr_eq(j, &job))
                {
                    return;
                }
                q.job = None;
                match result {
                    Err(e) => {
                        q.message = e.to_string();
                        if i == 2 && !q.ready && diff_id == v.vcs.diff_id {
                            v.vcs.diff = Arc::new(Diff {
                                message: e.to_string(),
                                ..Default::default()
                            });
                        }
                        q.stale = true
                    }
                    Ok((snapshot, pin)) => {
                        q.pinned = pin;
                        q.publish(snapshot, prefs.group_resume);
                        q.configure_folds(prefs);
                        if diff_id == v.vcs.diff_id
                            && v.group_mode() == Some(i)
                            && v.page == Page::Review
                            && (i != 1 || !v.vcs.pulls.busy)
                        {
                            if v.vcs.queues[i].current.is_some() {
                                v.jump_group(i, false, cx)
                            } else if i != 1 {
                                v.vcs.diff_id += 1;
                                v.vcs.diff = Arc::new(Diff {
                                    message: "No changes".into(),
                                    ..Default::default()
                                });
                                v.vcs.revision = None;
                            }
                        }
                    }
                }
                cx.notify()
            });
        })
        .detach()
    }
    pub(super) fn jump_group(&mut self, i: usize, keep_scroll: bool, cx: &mut Cx) {
        let g = &mut self.vcs;
        let q = &mut g.queues[i];
        let Some(id) = q.current else { return };
        let edit = &q.outline.edits[id];
        let file = &q.outline.files[edit.file];
        let path = file.path.clone();
        let anchor = q.anchor.or_else(|| edit.target());
        q.reveal();
        q.visited.insert(edit.file);
        let source = file.source.clone();
        let revision = if i == 1 {
            g.pulls
                .file_scroll
                .scroll_to_item(edit.file, ScrollStrategy::Center);
            g.pulls.source(edit.file).map(git::Revision::Pull)
        } else {
            q.pinned.clone()
        };
        self.visit(Page::Review, cx);
        if let Ok(source) = source {
            if self.vcs.diff.path == path
                && self
                    .vcs
                    .diff
                    .comparison
                    .as_ref()
                    .is_some_and(|d| Arc::ptr_eq(d, &source))
            {
                if !keep_scroll {
                    self.vcs
                        .finish_jump(anchor.map(|(l, n)| pulls::Target::Line(l, n)));
                    self.vcs.scroll_hunk();
                }
                return;
            }
            self.request_diff(
                path,
                revision,
                false,
                Some(source),
                anchor.map(|(l, n)| pulls::Target::Line(l, n)),
                cx,
            );
        } else {
            self.vcs.diff_id += 1;
            self.vcs.revision = revision;
            self.vcs.diff = Arc::new(Diff {
                message: source.err().unwrap(),
                ..Diff::for_path(&path, self.vcs.revision.as_ref())
            });
        }
    }
}
