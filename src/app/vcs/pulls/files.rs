use super::*;

impl Vcs {
    pub fn pull_source(&self) -> Option<&Source> {
        if let Some(git::Revision::Pull(source)) = &self.revision {
            Some(source)
        } else {
            None
        }
    }

    pub fn pull_index(&self) -> Option<usize> {
        let source = self.pull_source()?;
        let review = self.pulls.review.as_ref()?;
        if review.pull.number != source.number
            || review.pull.head_ref_oid != source.head
            || review.base != source.base
        {
            return None;
        }
        review
            .files
            .iter()
            .position(|f| f.filename == self.diff.path)
    }

    pub(in crate::app::vcs) fn finish_jump(&mut self, target: Option<Target>) {
        match target {
            Some(Target::Last) => self.hunk = self.diff.hunks.len().saturating_sub(1),
            Some(Target::Line(left, line)) => {
                if let Some(row) = self.diff.rows.iter().position(|r| {
                    let cell = if left { &r.a } else { &r.b };
                    cell.as_ref().is_some_and(|l| l.number == line)
                }) {
                    self.hunk = self
                        .diff
                        .hunks
                        .partition_point(|i| *i <= row)
                        .saturating_sub(1);
                    self.line_target = Some((row, left));
                    if !self.diff.compact.contains(&(row, 0)) {
                        self.expanded = true
                    }
                }
            }
            None => (),
        }
    }
}

impl Pulls {
    pub(in crate::app::vcs) fn source(&mut self, index: usize) -> Option<Source> {
        if let Some((_, source)) = self.sources.iter().find(|(i, _)| *i == index) {
            return Some(source.clone());
        }
        let review = self.review.as_ref()?;
        let source = review.source(review.files.get(index)?).ok()?;
        if self.sources.len() >= 6 {
            self.sources.pop_front();
        }
        self.sources.push_back((index, source.clone()));
        Some(source)
    }
}

impl Ide {
    pub(super) fn pull_file(&mut self, index: usize, target: Option<Target>, cx: &mut Cx) {
        let p = &mut self.vcs.pulls;
        let Some(source) = p.source(index) else {
            return;
        };
        let path = p.review.as_ref().unwrap().files[index].filename.clone();
        p.file_scroll.scroll_to_item(index, ScrollStrategy::Center);

        let prefetch = p.source(index + 1);
        self.request_diff(
            path,
            Some(git::Revision::Pull(source)),
            false,
            None,
            target,
            cx,
        );
        if let Some(source) = prefetch {
            let root = self.root.clone();
            cx.background_executor()
                .spawn(async move {
                    let _ = source.read(&root);
                })
                .detach()
        }
    }

    pub(in crate::app::vcs) fn step_pull_file(
        &mut self,
        next: bool,
        last: bool,
        w: &mut Window,
        cx: &mut Cx,
    ) {
        if self.vcs.pulls.busy {
            return;
        }
        let Some(i) = self.vcs.pull_index() else {
            return;
        };
        let Some(target) = i.checked_add_signed(if next { 1 } else { -1 }) else {
            return;
        };
        if target >= self.vcs.pulls.review.as_ref().unwrap().files.len() {
            return;
        }
        if self.vcs.pulls.tab == Tab::Groups {
            self.vcs.pulls.tab = Tab::Files;
            self.vcs.queues[1].active = false;
        }
        self.vcs.pulls.thread = None;
        self.pull_file(target, last.then_some(Target::Last), cx);
        self.focus_page(w, cx);
    }
}

impl Pulls {
    pub(in crate::app::vcs) fn group_sources(&self) -> Option<Vec<git::review::Entry>> {
        let review = self.review.as_ref()?;
        Some(
            review
                .files
                .iter()
                .enumerate()
                .map(|(i, file)| {
                    let source = self
                        .sources
                        .iter()
                        .find(|(index, _)| *index == i)
                        .map_or_else(|| review.source(file), |(_, source)| Ok(source.clone()));
                    git::review::Entry {
                        path: file.filename.clone(),
                        previous: file.previous_filename.clone(),
                        status: file.status.clone(),
                        source,
                    }
                })
                .collect(),
        )
    }
}
