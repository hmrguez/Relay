use super::*;
impl Ide {
    pub(in crate::app) fn apply_groups(&mut self, old: Behavior, cx: &mut Cx) {
        let new = cx.global::<Preferences>().behavior;
        let pull = self.vcs.pull_source().is_some();
        let reload = old.groups(pull)
            && !new.groups(pull)
            && !self.vcs.diff.path.is_empty()
            && (self.vcs.diff.comparison.is_some() || self.vcs.queues[usize::from(pull)].active);
        for i in 0..2 {
            if old.compression() != new.compression() {
                self.vcs.queues[i].configure_folds(new);
            }
            if !new.groups(i == 1)
                || old.rules() != new.rules()
                || old.group_files != new.group_files
                || old.group_mb != new.group_mb
            {
                let active = self.vcs.queues[i].active;
                self.vcs.queues[i] = Queue::default();
                if i == 1 && !new.groups(true) && self.vcs.pulls.tab == pulls::Tab::Groups {
                    self.vcs.pulls.tab = pulls::Tab::Files;
                }
                if active && new.groups(i == 1) {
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
