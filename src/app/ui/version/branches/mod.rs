mod commands;
mod entries;
mod keyboard;
mod list;
mod overlay;
#[cfg(test)]
mod tests;
use super::*;
use commands::actions;
use entries::entries;
use git::Operation as Op;
use std::cell::Cell;

const ROW: f32 = 30.;
const WIDTH: f32 = 338.;
const SUB: f32 = 318.;

// Reserve the adjacent column before the user opens a flyout so the
// highlighted ref never jumps, even on an 800-point window.
fn menu_left(x: f32, width: f32) -> f32 {
    let anchor = x.clamp(8., width - WIDTH - 8.);
    let last_left = width - WIDTH - SUB - 8.;
    if anchor > last_left && anchor < SUB + 8. {
        if anchor < width / 2. - WIDTH / 2. {
            last_left.max(8.)
        } else {
            SUB + 8.
        }
    } else {
        anchor
    }
}

#[derive(Clone, PartialEq, Eq)]
pub(crate) enum Prompt {
    Create(String),
    Rename(String),
    Worktree(String),
}
impl Prompt {
    fn title(&self) -> String {
        match self {
            Self::Create(b) => format!("New branch from {b}"),
            Self::Rename(b) => format!("Rename {b}"),
            Self::Worktree(b) => format!("New worktree from {b}"),
        }
    }
    fn operation(&self, q: String) -> Op {
        match self {
            Self::Create(b) => Op::CreateFrom(b.clone(), q),
            Self::Rename(b) => Op::Rename(b.clone(), q),
            Self::Worktree(b) => Op::Worktree(b.clone(), q),
        }
    }
}

#[derive(Default)]
pub(crate) struct BranchMenu {
    pub(in crate::app::ui) anchor: Rc<Cell<Point<Pixels>>>,
    folded: HashSet<String>,
    submenu: Option<(String, usize)>,
    hover: u64,
    hovered: Option<(usize, bool, Point<Pixels>)>,
    files: Vec<String>,
    loading: bool,
    sub_scroll: ScrollHandle,
}

enum Kind {
    Action(A),
    Quick(A),
    Group(String),
    Ref(String),
}
struct Entry {
    label: String,
    icon: &'static str,
    kind: Kind,
    level: usize,
    detail: String,
}
impl Entry {
    fn action(label: String, icon: &'static str, a: A) -> Self {
        Self::new(label, icon, Kind::Action(a))
    }
    fn quick(label: &str, icon: &'static str, action: A) -> Self {
        Self::new(label.into(), icon, Kind::Quick(action))
    }
    fn new(label: String, icon: &'static str, kind: Kind) -> Self {
        Self {
            label,
            icon,
            kind,
            level: 0,
            detail: String::new(),
        }
    }
    fn detail(&self, cx: &App) -> String {
        match &self.kind {
            Kind::Action(a) | Kind::Quick(a) => hint(a, cx),
            _ => self.detail.clone(),
        }
    }
    fn group(label: &str, key: String, level: usize) -> Self {
        Self {
            label: label.into(),
            icon: "folder",
            kind: Kind::Group(key),
            level,
            detail: String::new(),
        }
    }
}
// Quick actions are individual focus targets sharing one visual row.
fn quick_count(rows: &[Entry]) -> usize {
    rows.iter()
        .take_while(|r| matches!(r.kind, Kind::Quick(_)))
        .count()
}
fn visual_row(index: usize, quick: usize) -> usize {
    index.saturating_sub(quick.saturating_sub(1))
}
fn vertical_step(i: usize, count: usize, quick: usize, down: bool) -> usize {
    if down {
        (i + 1).max(quick) % count
    } else if i < quick.max(1) {
        count - 1
    } else if i == quick {
        0
    } else {
        i - 1
    }
}

impl BranchMenu {
    pub(crate) fn collapse_default_groups(&mut self) {
        self.folded
            .extend(["Local", "Remote", "Tags"].map(String::from));
    }
    pub(crate) fn reset(&mut self) {
        self.hovered = None;
        self.set_submenu(None);
    }
    fn set_submenu(&mut self, branch: Option<String>) {
        self.hover += 1;
        self.sub_scroll = Default::default();
        self.submenu = branch.map(|b| (b, 0));
    }
}
impl Ide {
    pub(crate) fn working_files(&mut self, base: String, cx: &mut Cx) {
        self.picker.branches.files.clear();
        self.picker.branches.loading = true;
        let root = self.root.clone();
        let id = self.load_id;
        let rev = base.clone();
        let task = cx
            .background_executor()
            .spawn(async move { git::working_files(&root, &rev) });
        cx.spawn(async move |weak, cx| {
            let result = task.await;
            let _ = weak.update(cx, |v, cx| {
                if v.load_id == id && v.picker.mode == Some(Picker::WorkingFiles(base)) {
                    v.picker.branches.loading = false;
                    match result {
                        Ok(files) => v.picker.branches.files = files,
                        Err(e) => v.status = e.to_string(),
                    }
                    cx.notify()
                }
            });
        })
        .detach()
    }
    fn branch_rows(&self, cx: &App) -> Vec<Entry> {
        let q = self.picker.filter.read(cx).value().trim().to_lowercase();
        match &self.picker.mode {
            Some(Picker::BranchActions(b)) => actions(&self.vcs.repo, b)
                .into_iter()
                .filter(|e| utils::fuzzy(&e.label, &q).is_some())
                .collect(),
            Some(Picker::WorkingFiles(b)) => {
                let range = git::review::Range::Working(b.clone());
                let label = "Review comparison in Groups";
                let groups = (cx.global::<Preferences>().behavior.range_enabled(&range)
                    && !self.picker.branches.files.is_empty()
                    && utils::fuzzy(label, &q).is_some())
                .then(|| {
                    Entry::action(
                        label.to_string(),
                        "review",
                        A::Git(GitAction::ReviewRange(range)),
                    )
                });
                groups
                    .into_iter()
                    .chain(
                        self.picker
                            .branches
                            .files
                            .iter()
                            .filter(|f| utils::fuzzy(f, &q).is_some())
                            .map(|f| {
                                Entry::action(
                                    f.clone(),
                                    "review",
                                    A::Git(GitAction::CompareFile(f.clone(), b.clone())),
                                )
                            }),
                    )
                    .collect()
            }
            _ => entries(&self.vcs.repo, &self.picker.branches.folded, &q),
        }
    }
}
