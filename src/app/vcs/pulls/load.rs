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
        if !same {
            p.review = None;
            p.viewed.clear();
            p.tab = Tab::Files;
            p.file_scroll = Default::default();
        }
        let path = same.then(|| self.vcs.diff.path.clone());
        p.editor = None;
        p.browsing = false;
        p.thread = None;
        self.visit(Page::Review, cx);
        self.focus_page(w, cx);
        if !keep_position {
            self.vcs.diff_id += 1;
            self.vcs.revision = None;
            self.vcs.diff = Arc::new(Diff {
                message: format!("Loading #{}…", pull.number),
                ..Default::default()
            });
        }
        let diff_id = self.vcs.diff_id;
        let task = cx
            .background_executor()
            .spawn(async move { api::load(&root, pull) });
        cx.spawn(async move |weak, cx| {
            let result = task.await;
            let _ = weak.update(cx, |v, cx| {
                let p = &mut v.vcs.pulls;
                if id != (v.load_id, p.generation) {
                    return;
                }
                p.busy = false;
                let active = diff_id == v.vcs.diff_id;
                match result {
                    Ok(review) => {
                        let unchanged = p.review.as_ref().is_some_and(|r| {
                            r.pull.head_ref_oid == review.pull.head_ref_oid && r.base == review.base
                        });
                        if !unchanged {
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
                        if let Some(row) = p.rows.iter_mut().find(|row| row.url == review.pull.url)
                        {
                            *row = review.pull.clone()
                        }
                        p.review = Some(review);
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
