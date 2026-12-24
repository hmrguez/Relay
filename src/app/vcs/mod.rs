use super::*;
use std::cell::OnceCell;
pub mod groups;
mod log;
pub mod pulls;
use git::{Change, Commit, Diff, Filter, Operation as Op, Repo};
pub use log::{BranchRow, GraphRow, RefGroup};
#[derive(Clone, PartialEq)]
pub enum GitAction {
    Guided(groups::Action),
    ReviewRange(git::review::Range),
    Pull(pulls::Action),
    Toggle,
    Refresh,
    Console(bool),
    Branches,
    Filter(Filter),
    More,
    Select(usize),
    Diff(String, Option<String>),
    CompareFile(String, String),
    Next(bool),
    ToggleDiff(bool),
    Expand,
    CommitFile,
    Check(String),
    Group(bool),
    Fold(bool),
    Amend,
    Message(String),
    Commit(bool),
    Run(Op),
    Execute(Op),
    Menu(Option<Point<Pixels>>),
    History(bool),
    Blame,
    FileDiff,
    Copy(String),
    CloseMenu,
}
pub struct Vcs {
    pub queues: [groups::Queue; 3],
    pub pulls: pulls::Pulls,
    pub repo: Repo,
    branch_rows: OnceCell<Vec<BranchRow>>,
    pub log: Vec<Commit>,
    commit_rows: log::CommitRows,
    pub files: Vec<Change>,
    pub selected: Option<usize>,
    pub filter: Filter,
    pub visible: bool,
    pub console: bool,
    pub branches: bool,
    pub output: String,
    pub retry_push: Option<git::PushTarget>,
    pub message: Field,
    pub search: Field,
    pub branch_search: Field,
    pub checked: HashMap<String, selection::Check>,
    pub folded: [bool; 2],
    pub amend: bool,
    pub busy: bool,
    pub diff: Arc<Diff>,
    pub revision: Option<git::Revision>,
    pub hunk: usize,
    pub scroll: UniformListScrollHandle,
    pub wrapped: Option<ListState>,
    reveal_hunk: bool,
    line_target: Option<(usize, bool)>,
    pub unified: bool,
    manual_layout: bool,
    pub horizontal: horizontal::Horizontal,
    pub expanded: bool,
    pub menu: Option<Point<Pixels>>,
    pub menu_index: usize,
    pub range: (usize, usize),
    pub error: String,
    pub log_focus: FocusHandle,
    pub log_scroll: UniformListScrollHandle,
    version: u64,
    details: u64,
    diff_id: u64,
    draft: String,
    draft_revision: u64,
}
impl Vcs {
    pub fn new(w: &mut Window, cx: &mut Cx) -> Self {
        let search = cx.new(|cx| InputState::new(w, cx).placeholder("Text or hash"));
        let branch_search = cx.new(|cx| InputState::new(w, cx).placeholder("Branch or tag"));
        let message = cx.new(|cx| {
            InputState::new(w, cx)
                .multi_line(true)
                .placeholder("Commit Message")
        });
        for field in [&search, &branch_search, &message] {
            cx.subscribe(field, |ide, field, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    if field == ide.vcs.branch_search {
                        ide.vcs.branch_rows.take();
                    } else if field == ide.vcs.search {
                        ide.vcs.commit_rows = Default::default();
                    } else if field == ide.vcs.message {
                        ide.vcs.draft_revision += 1;
                    }
                }
                cx.notify()
            })
            .detach()
        }
        Self {
            queues: Default::default(),
            pulls: pulls::Pulls::new(w, cx),
            repo: Default::default(),
            branch_rows: Default::default(),
            log: vec![],
            commit_rows: Default::default(),
            files: vec![],
            selected: None,
            filter: Default::default(),
            visible: false,
            console: false,
            branches: cx.global::<Preferences>().behavior.log_branches,
            output: String::new(),
            retry_push: None,
            message,
            search,
            branch_search,
            checked: Default::default(),
            folded: [false; 2],
            amend: false,
            busy: false,
            diff: Default::default(),
            revision: None,
            hunk: 0,
            scroll: Default::default(),
            wrapped: None,
            reveal_hunk: false,
            line_target: None,
            unified: false,
            manual_layout: false,
            horizontal: Default::default(),
            expanded: cx.global::<Preferences>().behavior.expand_diff,
            menu: None,
            menu_index: 0,
            range: (1, 1),
            error: String::new(),
            log_focus: cx.focus_handle(),
            log_scroll: UniformListScrollHandle::new(),
            version: 0,
            details: 0,
            diff_id: 0,
            draft: String::new(),
            draft_revision: 0,
        }
    }
    pub fn current(&self) -> Option<&Commit> {
        self.selected.and_then(|i| self.log.get(i))
    }
    pub fn menu_items(&self) -> Vec<(String, IdeCommand)> {
        use IdeCommand as A;
        let (a, b) = self.range;
        vec![
            ("Commit File…".into(), A::Git(GitAction::CommitFile)),
            ("Show Diff".into(), A::Git(GitAction::FileDiff)),
            ("Show History".into(), A::Git(GitAction::History(false))),
            (
                format!("Show History for Selection  ·  {a}–{b}"),
                A::Git(GitAction::History(true)),
            ),
            ("Annotate with Git Blame".into(), A::Git(GitAction::Blame)),
            (
                "Show Git Log".into(),
                A::Git(GitAction::Filter(Default::default())),
            ),
            ("Branches…".into(), A::Pick(Picker::Branches)),
        ]
    }
}
mod actions;
mod changes;
pub(super) mod horizontal;
mod operations;
mod review;
mod selection;
