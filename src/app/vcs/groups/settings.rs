use super::*;
impl Behavior {
    pub(in crate::app) fn range_enabled(self, range: &git::review::Range) -> bool {
        self.review_groups
            && match range {
                git::review::Range::Commit(_) => self.group_history,
                git::review::Range::Working(_) => self.group_branches,
            }
    }
    pub(super) fn available(self, i: usize, q: &Queue) -> bool {
        if i == 2 {
            q.range.as_ref().is_some_and(|r| self.range_enabled(r))
        } else {
            self.groups(i == 1)
        }
    }
}
impl Ide {
    pub(in crate::app) fn apply_groups(&mut self, old: Behavior, cx: &mut Cx) {
        let new = cx.global::<Preferences>().behavior;
        let pull = self.vcs.pull_source().is_some();
        let current = if self.vcs.queues[2].active {
            2
        } else {
            usize::from(pull)
        };
        let q = &self.vcs.queues[current];
        let reload = old.available(current, q)
            && !new.available(current, q)
            && !self.vcs.diff.path.is_empty()
            && (self.vcs.diff.comparison.is_some() || q.active);
        for i in 0..3 {
            let enabled = new.available(i, &self.vcs.queues[i]);
            if old.compression() != new.compression() {
                self.vcs.queues[i].configure_folds(new);
            }
            if !enabled
                || old.rules() != new.rules()
                || old.group_files != new.group_files
                || old.group_mb != new.group_mb
            {
                let active = self.vcs.queues[i].active;
                let range = self.vcs.queues[i].range.take();
                self.vcs.queues[i] = Queue::default();
                if i == 1 && !new.groups(true) && self.vcs.pulls.tab == pulls::Tab::Groups {
                    self.vcs.pulls.tab = pulls::Tab::Files;
                }
                if active && enabled {
                    self.vcs.queues[i].range = range;
                    self.vcs.queues[i].active = true;
                    self.index_groups(i, cx);
                }
            }
        }

        if reload {
            self.request_diff(
                self.vcs.diff.path.clone(),
                self.vcs.revision.clone(),
                false,
                None,
                None,
                cx,
            );
        }
    }
}
