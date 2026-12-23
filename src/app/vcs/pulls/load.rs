use super::*;
impl Ide {
    pub(super) fn load_pull(&mut self, pull: Pull, w: &mut Window, cx: &mut Cx) {
        let keep_position = self.vcs.pull_index().is_some()
            && self
                .vcs
                .pulls
                .review
                .as_ref()
                .is_some_and(|r| r.pull.url == pull.url);
        let p = &mut self.vcs.pulls;
        let id = (self.load_id, p.begin());
        let root = self.root.clone();
        let same = p.review.as_ref().is_some_and(|r| r.pull.url == pull.url);
        let mut rows = same.then(|| p.rows.clone());
        p.opening = (!same).then(|| pull.clone());
        if !same {
            self.vcs.queues[1] = Default::default();
            p.review = None;
            p.viewed.clear();
            p.tab = Tab::Files;
            p.file_scroll = Default::default();
        }
        let path = same.then(|| self.vcs.diff.path.clone());
        if !same || p.browsing {
            p.editor = None;
            p.thread = None;
        }
        p.browsing = false;
        self.visit(Page::Review, cx);
        if self.vcs.pulls.editor.is_none() {
            self.focus_page(w, cx);
        }
        if !keep_position {
            self.vcs.diff_id += 1;
            self.vcs.queues[2] = Default::default();
            self.vcs.revision = None;
            self.vcs.diff = Arc::new(Diff {
                loading: true,
                ..Default::default()
            });
        }
        let diff_id = self.vcs.diff_id;
        let task = cx.background_executor().spawn(async move {
            let mut review = api::load(&root, pull)?;
            if let Some(rows) = &mut rows {
                review.pull.refresh_stack(&root, rows);
            }
            Ok::<_, anyhow::Error>((review, rows))
        });
        cx.spawn(async move |weak, cx| {
            let result = task.await;
            let _ = weak.update(cx, |v, cx| {
                let p = &mut v.vcs.pulls;
                if id != (v.load_id, p.generation) {
                    return;
                }
                p.busy = false;
                p.opening = None;
                let active = diff_id == v.vcs.diff_id;
                match result {
                    Ok((review, rows)) => {
                        let unchanged = p.review.as_ref().is_some_and(|r| {
                            r.pull.head_ref_oid == review.pull.head_ref_oid
                                && r.base == review.base
                                && r.pull.base_ref_oid == review.pull.base_ref_oid
                                && r.files
                                    .iter()
                                    .map(|f| &f.filename)
                                    .eq(review.files.iter().map(|f| &f.filename))
                        });
                        if !unchanged {
                            v.vcs.queues[1] = Default::default();
                            p.sources.clear();
                            p.viewed.clear();
                        }
                        let i = review
                            .files
                            .iter()
                            .position(|f| Some(&f.filename) == path.as_ref())
                            .unwrap_or_default();
                        let empty = review.files.is_empty();
                        if let Some(draft) = p.drafts.get_mut(&review.pull.url)
                            && draft.head != review.pull.head_ref_oid
                        {
                            draft.decision = api::Decision::Comment;
                        }
                        if let Some(rows) = rows {
                            p.rows = rows;
                        } else if let Some(row) =
                            p.rows.iter_mut().find(|row| row.url == review.pull.url)
                        {
                            *row = review.pull.clone()
                        }
                        // Thread order may change while refreshing the discussion.
                        p.thread = p.thread.and_then(|i| {
                            let old = p.review.as_ref()?.discussion.review_threads.get(i)?;
                            let id = old.comments.first()?.database_id?;
                            review.discussion.review_threads.iter().position(|t| {
                                t.comments.first().and_then(|c| c.database_id) == Some(id)
                            })
                        });
                        p.review = Some(review);
                        let prefs = cx.global::<Preferences>().behavior;
                        let grouped = active
                            && prefs.groups(true)
                            && !empty
                            && (p.tab == Tab::Groups
                                || (!same && prefs.group_remember && v.settings.review_groups[1]));
                        if grouped {
                            p.tab = Tab::Groups;
                            v.vcs.queues[1].active = true;
                        } else if p.tab == Tab::Groups {
                            p.tab = Tab::Files;
                            v.vcs.queues[1].active = false;
                        }

                        if active && !(unchanged && keep_position && v.vcs.diff.message.is_empty())
                        {
                            if empty {
                                v.vcs.diff = Arc::new(Diff {
                                    message: "No changed files".into(),
                                    ..Default::default()
                                })
                            } else {
                                v.pull_file(i, None, cx)
                            }
                        }
                        if grouped && active {
                            v.index_groups(1, cx)
                        }
                    }
                    Err(e) => {
                        p.error = e.to_string();
                        p.browsing = p.review.is_none();
                        if active && !keep_position {
                            v.vcs.diff = Arc::new(Diff {
                                message: "Could not load pull request".into(),
                                ..Default::default()
                            })
                        }
                    }
                }
                cx.notify()
            });
        })
        .detach()
    }
}
