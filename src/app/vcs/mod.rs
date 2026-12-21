use super::*;
use git::{Change, Commit, Diff, Filter, Operation as Op, Repo};
#[derive(Clone, PartialEq)]
pub enum GitAction {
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
    pub repo: Repo,
    pub log: Vec<Commit>,
    pub files: Vec<Change>,
    pub selected: Option<usize>,
    pub filter: Filter,
    pub visible: bool,
    pub console: bool,
    pub branches: bool,
    pub output: String,
    pub message: Field,
    pub search: Field,
    pub branch_search: Field,
    pub checked: HashSet<String>,
    pub folded: [bool; 2],
    pub amend: bool,
    pub busy: bool,
    pub diff: Arc<Diff>,
    pub revision: Option<git::Revision>,
    pub hunk: usize,
    pub scroll: UniformListScrollHandle,
    pub unified: bool,
    manual_layout: bool,
    pub horizontal_limit: f32,
    pub expanded: bool,
    pub x: f32,
    pub menu: Option<Point<Pixels>>,
    pub menu_index: usize,
    pub range: (usize, usize),
    pub error: String,
    pub log_focus: FocusHandle,
    pub log_scroll: UniformListScrollHandle,
    rows: std::cell::OnceCell<Vec<LogRow>>,
    indexes: indexes::Indexes,
    version: u64,
    details: u64,
    diff_id: u64,
    draft: String,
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
        cx.subscribe(&search, |v, _, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change) {
                v.vcs.rows.take();
                v.vcs.log_scroll.scroll_to_item(0, ScrollStrategy::Top);
            }
            cx.notify()
        })
        .detach();
        cx.subscribe(&branch_search, |v, _, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change) {
                v.vcs.indexes.branches.take();
            }
            cx.notify()
        })
        .detach();
        cx.subscribe(&message, |_, _, _: &InputEvent, cx| cx.notify())
            .detach();
        Self {
            repo: Default::default(),
            log: vec![],
            files: vec![],
            selected: None,
            filter: Default::default(),
            visible: false,
            console: false,
            branches: cx.global::<Preferences>().behavior.log_branches,
            output: String::new(),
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
            unified: false,
            manual_layout: false,
            horizontal_limit: 0.,
            expanded: cx.global::<Preferences>().behavior.expand_diff,
            x: 0.,
            menu: None,
            menu_index: 0,
            range: (1, 1),
            error: String::new(),
            log_focus: cx.focus_handle(),
            log_scroll: Default::default(),
            rows: Default::default(),
            indexes: Default::default(),
            version: 0,
            details: 0,
            diff_id: 0,
            draft: String::new(),
        }
    }
    fn hunk_index(&self) -> Option<usize> {
        let hunks = if self.unified {
            &self.diff.unified_hunks
        } else {
            &self.diff.hunks
        };
        hunks.get(self.hunk).map(|&row| {
            let view = if self.unified {
                &self.diff.compact_unified
            } else {
                &self.diff.compact
            };
            if self.expanded {
                row
            } else {
                view.partition_point(|(i, _)| *i < row)
            }
        })
    }
    pub fn pan_horizontal(&mut self, dx: f32) {
        self.x = (self.x + dx).clamp(0., self.horizontal_limit);
    }
    pub fn pan_review(&mut self, key: &str) {
        let handle = self.scroll.0.borrow().base_handle.clone();
        let mut offset = handle.offset();
        let page = (handle.bounds().size.height - px(22.)).max(px(22.));
        match key {
            "up" => offset.y += px(22.),
            "down" => offset.y -= px(22.),
            "pageup" => offset.y += page,
            "pagedown" => offset.y -= page,
            "home" => offset.y = px(0.),
            "end" => offset.y = -handle.max_offset().height,
            "left" => return self.pan_horizontal(-32.),
            "right" => return self.pan_horizontal(32.),
            _ => return,
        }
        handle.set_offset(offset);
    }
    fn scroll_hunk(&self) {
        if let Some(index) = self.hunk_index() {
            self.scroll
                .scroll_to_item_strict(index, ScrollStrategy::Center);
        }
    }

    // Keep the selected change in sight when the shell, log or agent takes
    // vertical space. Leave the user's scroll position alone elsewhere.
    pub fn fit_review(&mut self, height: f32, width: f32, threshold: f32) {
        let compact = width < threshold;
        if !self.manual_layout && compact != self.unified {
            self.unified = compact;
            self.x = 0.;
            self.scroll_hunk();
        }
        let usable = if self.unified {
            width - 60.
        } else {
            width / 2. - 50.
        };
        self.horizontal_limit = (self.diff.max_width as f32 * 8. - usable).max(0.);
        self.x = self.x.min(self.horizontal_limit);
        let Some(index) = self.hunk_index() else {
            return;
        };
        let handle = self.scroll.0.borrow().base_handle.clone();
        let bottom = (index + 1) as f32 * 22. + f32::from(handle.offset().y);
        let previous = f32::from(handle.bounds().size.height);
        let viewport = height - 42. - 33. - 2.;
        if previous > viewport + 0.5 && bottom > viewport && bottom <= previous + 0.5 {
            self.scroll_hunk();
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
mod history;
mod indexes;
pub(super) use indexes::ChangeRow;
mod operations;
pub(super) use history::LogRow;
