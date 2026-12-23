use super::*;
use crate::{
    git::review::{Budget, Job, Snapshot},
    review::{Outline, Rules},
};
use preferences::Behavior;
use std::sync::atomic::Ordering::Relaxed;
mod folds;
mod keys;
mod load;
mod navigate;
mod resume;

impl Behavior {
    pub fn groups(self, pull: bool) -> bool {
        self.review_groups
            && if pull {
                self.group_pulls
            } else {
                self.group_local
            }
    }
    fn rules(self) -> Rules {
        Rules {
            origins: self.group_origins,
            fragments: self.group_fragments,
            similar: self.group_similar,
            copies: self.group_copies,
            minimum: self.group_minimum.into(),
            spacing: self.group_spacing,
            receivers: self.group_receivers,
            props: self.group_props,
            order: self.group_order,
            syntax: self.group_syntax,
            next: self.group_next,
            react: self.group_react,
            links: self.group_links,
            prioritize: self.group_risk,
        }
    }
    fn budget(self) -> Budget {
        Budget {
            files: self.group_files.into(),
            bytes: usize::from(self.group_mb) * 1_000_000,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Action {
    Show(bool),
    Compare(bool),
    ToggleSet,
    ExpandAll,
    Promote,
    Inspect,
    Select(usize),
    Check(usize),
    ToggleCheck,
    Overview,
    File,
    FileEdits(usize),
    Unchecked,
    Refresh,
    Related,
    Search,
}
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    #[default]
    Overview,
    Group(usize),
    File(usize),
    Links(usize),
    Search,
    Unchecked,
}
#[derive(Default)]
pub struct Queue {
    pub range: Option<git::review::Range>,
    pub pinned: Option<git::Revision>,
    pub folds: folds::Folds,
    pub comparing: bool,
    pub active: bool,
    pub search: Option<Field>,
    pub query: String,
    pub level: Level,
    pub current: Option<usize>,
    pub outline: Outline,
    pub checked: HashSet<usize>,
    pub visited: HashSet<usize>,
    pub scroll: UniformListScrollHandle,
    pub stale: bool,
    pub message: String,
    pub job: Option<Arc<Job>>,
    pub ready: bool,
    pub local: Option<git::review::Stamp>,
    pub anchor: Option<(bool, usize)>,
    pub changed: Option<(usize, usize)>,
}
impl Drop for Queue {
    fn drop(&mut self) {
        if let Some(job) = self.job.take() {
            job.cancelled.store(true, Relaxed)
        }
    }
}
impl Queue {
    pub fn ids(&self) -> Vec<usize> {
        let out = &self.outline;
        match self.level {
            Level::Overview => out.groups.iter().map(|g| g.members[0]).collect(),
            Level::Group(i) => out.groups[i]
                .members
                .iter()
                .copied()
                .filter(|id| !self.folds.hidden.contains(id))
                .collect(),
            Level::File(i) => out
                .edits
                .iter()
                .enumerate()
                .filter(|(_, e)| e.file == i)
                .map(|(i, _)| i)
                .collect(),
            Level::Links(i) => {
                let mut seen = HashSet::new();
                out.edits[i]
                    .links
                    .iter()
                    .map(|(id, _)| *id)
                    .filter(|id| seen.insert(*id))
                    .collect()
            }
            Level::Search => out
                .groups
                .iter()
                .flat_map(|g| {
                    g.members.iter().copied().filter(|&id| {
                        let e = &out.edits[id];
                        let text = format!(
                            "{} {} {} {}",
                            g.title, out.files[e.file].path, e.symbol, e.reason
                        )
                        .to_lowercase();
                        self.query
                            .split_whitespace()
                            .all(|word| text.contains(word))
                    })
                })
                .collect(),
            Level::Unchecked => out
                .groups
                .iter()
                .flat_map(|g| g.members.iter().copied())
                .filter(|i| !self.checked.contains(i))
                .collect(),
        }
    }
    pub fn selected(&self) -> Option<usize> {
        self.current.map(|i| {
            if self.level == Level::Overview {
                self.outline.groups[self.outline.owners[i]].members[0]
            } else {
                i
            }
        })
    }
    pub fn reveal(&self) {
        if let Some(i) = self
            .ids()
            .iter()
            .position(|id| Some(*id) == self.selected())
        {
            self.scroll.scroll_to_item(i, ScrollStrategy::Center);
        }
    }
    pub fn progress(&self) -> usize {
        self.job.as_ref().map_or(0, |j| j.done.load(Relaxed))
    }
    fn check(&mut self, id: usize) {
        if !self.stale
            && self.outline.edits.get(id).is_some()
            && self.job.is_none()
            && !self.checked.remove(&id)
        {
            self.checked.insert(id);
        }
    }
}

impl Ide {
    pub(in crate::app) fn group_mode(&self) -> Option<usize> {
        if self.panel == Panel::Commit && self.vcs.queues[2].active {
            return Some(2);
        }
        let i = usize::from(self.panel == Panel::Pulls);
        (self.panel == Panel::Commit || (i == 1 && !self.vcs.pulls.browsing))
            .then_some(i)
            .filter(|i| self.vcs.queues[*i].active)
    }
    pub(in crate::app) fn active_groups(&self) -> Option<&Queue> {
        let i = self.group_mode()?;
        let q = &self.vcs.queues[i];
        let edit = q.outline.edits.get(q.current?)?;
        let file = &q.outline.files[edit.file];
        let same = self
            .vcs
            .diff
            .comparison
            .as_ref()
            .zip(file.source.as_ref().ok())
            .is_some_and(|(a, b)| Arc::ptr_eq(a, b));
        (same && self.vcs.diff.path == file.path).then_some(q)
    }
}
mod settings;
