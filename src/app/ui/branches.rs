use super::*;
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
    pub(super) anchor: Rc<Cell<Point<Pixels>>>,
    folded: HashSet<String>,
    submenu: Option<(String, usize)>,
    hover: u64,
    hovered: Option<(usize, bool)>,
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
    line: bool,
    detail: String,
}
impl Entry {
    fn action(label: String, icon: &'static str, a: A) -> Self {
        Self::command(label, icon, Kind::Action(a))
    }
    fn quick(label: &str, icon: &'static str, action: A) -> Self {
        Self::command(label.into(), icon, Kind::Quick(action))
    }
    fn command(label: String, icon: &'static str, kind: Kind) -> Self {
        Self {
            label,
            icon,
            kind,
            line: false,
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
    fn separated(mut self) -> Self {
        self.line = true;
        self
    }
    fn group(label: &str, key: String, level: usize) -> Self {
        Self {
            label: label.into(),
            icon: "folder",
            kind: Kind::Group(key),
            line: level == 0,
            level,
            detail: String::new(),
        }
    }
}
fn run(op: Op) -> A {
    A::Git(GitAction::Run(op))
}
fn prompt(p: Prompt) -> A {
    A::Pick(Picker::BranchPrompt(p))
}
fn log(branch: String) -> A {
    A::Git(GitAction::Filter(git::Filter {
        branch,
        ..Default::default()
    }))
}
fn actions(repo: &git::Repo, b: &str) -> Vec<Entry> {
    let current = &repo.branch;
    let active = b == current;
    let local = repo.locals.iter().any(|r| r == b);
    let tracks = repo.upstreams.contains_key(b);
    let item = Entry::action;
    let mut list = Vec::new();
    if !active {
        list.push(item("Checkout".into(), "branch", run(repo.checkout(b))));
    }
    list.push(item(
        format!("New Branch from {b}…"),
        "plus",
        prompt(Prompt::Create(b.into())),
    ));
    if local && !active {
        if !current.is_empty() {
            list.push(item(
                format!("Checkout and Rebase onto {current}"),
                "arrow-up",
                run(Op::SwitchRebase(b.into(), current.clone())),
            ));
        }
        if tracks {
            list.push(item(
                "Checkout and Update".into(),
                "arrow-down",
                run(Op::SwitchUpdate(b.into())),
            ));
        }
    }
    if !active {
        list.push(
            item(
                format!(
                    "Compare with {}",
                    if current.is_empty() { "HEAD" } else { current }
                ),
                "history",
                log(format!("HEAD...{b}")),
            )
            .separated(),
        );
    }
    list.push(item(
        "Show Diff with Working Tree".into(),
        "split",
        A::Pick(Picker::WorkingFiles(b.into())),
    ));
    list.push(item("Show in Git Log".into(), "branch", log(b.into())));
    if !active {
        list.push(
            item(
                format!("Rebase Current onto {b}"),
                "arrow-up",
                run(Op::Rebase(b.into())),
            )
            .separated(),
        );
        list.push(item(
            format!("Merge {b} into Current"),
            "arrow-down",
            run(Op::Merge(b.into())),
        ));
    }
    list.push(
        item(
            "New Worktree…".into(),
            "folder",
            prompt(Prompt::Worktree(b.into())),
        )
        .separated(),
    );
    if active {
        list.push(item("Update Project…".into(), "arrow-down", run(Op::Pull)));
        list.push(item("Push…".into(), "arrow-up", run(Op::Push)));
    } else if tracks {
        list.push(item(
            "Push…".into(),
            "arrow-up",
            run(Op::PushBranch(b.into())),
        ));
    }
    list.push(
        item(
            "Copy Name".into(),
            "copy",
            A::Git(GitAction::Copy(b.into())),
        )
        .separated(),
    );
    if local {
        list.push(item(
            "Rename…".into(),
            "compose",
            prompt(Prompt::Rename(b.into())),
        ));
        if !active {
            list.push(item("Delete…".into(), "delete", run(Op::Delete(b.into()))));
        }
    }
    list
}

fn entries(repo: &git::Repo, folded: &HashSet<String>, q: &str) -> Vec<Entry> {
    let mut rows = vec![
        Entry::quick("Update", "arrow-down", run(Op::Pull)),
        Entry::quick("Push", "arrow-up", run(Op::Push)),
        Entry::quick("Fetch", "refresh", A::Git(GitAction::Execute(Op::Fetch))),
        Entry::action("New Branch…".into(), "plus", A::Pick(Picker::NewBranch)).separated(),
        Entry::action(
            "New Worktree…".into(),
            "folder",
            prompt(Prompt::Worktree("HEAD".into())),
        ),
    ];
    rows.retain(|e| utils::fuzzy(&e.label, q).is_some());
    for (group, refs) in [
        ("Recent", &repo.recent),
        ("Local", &repo.locals),
        ("Remote", &repo.remotes),
        ("Tags", &repo.tags),
    ] {
        if refs.is_empty() || (group == "Recent" && !q.is_empty()) {
            continue;
        }
        let mut refs: Vec<_> = refs
            .iter()
            .filter(|r| utils::fuzzy(r, q).is_some())
            .collect();
        if refs.is_empty() {
            continue;
        }
        if group == "Local" {
            // Lift the whole namespace containing HEAD, preserving its tree.
            let prefix = repo.branch.split('/').next();
            refs.sort_by_key(|r| r.split('/').next() != prefix);
        }
        if q.is_empty() {
            rows.push(Entry::group(group, group.into(), 0));
            if folded.contains(group) {
                continue;
            }
        }
        // Keep namespace folders separate for local, remote and tag refs.
        let mut seen = HashSet::new();
        'refs: for b in refs {
            let mut level = 1;
            let mut label = b.as_str();
            if q.is_empty() && group != "Recent" {
                let mut key = group.to_string();
                while let Some((folder, rest)) = label.split_once('/') {
                    key.push('/');
                    key.push_str(folder);
                    if seen.insert(key.clone()) {
                        rows.push(Entry::group(folder, key.clone(), level));
                    }
                    if folded.contains(&key) {
                        continue 'refs;
                    }
                    level += 1;
                    label = rest;
                }
            }
            rows.push(Entry {
                label: label.into(),
                icon: if b == &repo.branch || group == "Tags" {
                    "tag"
                } else {
                    "branch"
                },
                kind: Kind::Ref(b.clone()),
                level: level.min(6),
                line: false,
                detail: repo.upstreams.get(b).cloned().unwrap_or_default(),
            });
        }
    }
    for e in [
        Entry::action("Stash Changes…".into(), "inbox", run(Op::Stash)).separated(),
        Entry::action("Apply Latest Stash…".into(), "arrow-up", run(Op::Apply)),
    ] {
        if utils::fuzzy(&e.label, q).is_some() {
            rows.push(e)
        }
    }
    rows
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
    pub(crate) fn collapse_local(&mut self) {
        self.folded.insert("Local".into());
    }
    pub(crate) fn reset(&mut self) {
        self.submenu = None;
        self.hover += 1;
        self.hovered = None;
        self.sub_scroll = ScrollHandle::new();
    }
    fn open(&mut self, b: String) {
        self.reset();
        self.submenu = Some((b, 0));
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
            Some(Picker::WorkingFiles(b)) => self
                .picker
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
                })
                .collect(),
            _ => entries(&self.vcs.repo, &self.picker.branches.folded, &q),
        }
    }
    fn branch_select(&mut self, i: usize, child: bool, w: &mut Window, cx: &mut Cx) {
        let rows = if child {
            let Some((b, _)) = &self.picker.branches.submenu else {
                return;
            };
            actions(&self.vcs.repo, b)
        } else {
            self.picker.selected = i;
            self.branch_rows(cx)
        };
        let Some(row) = rows.into_iter().nth(i) else {
            return;
        };
        match row.kind {
            Kind::Quick(a) | Kind::Action(a) => self.act(a, w, cx),
            Kind::Group(group) => {
                self.picker.branches.reset();
                if !self.picker.branches.folded.remove(&group) {
                    self.picker.branches.folded.insert(group);
                }
            }
            Kind::Ref(b) => self.picker.branches.open(b),
        }
        cx.notify();
    }
    fn dismiss_branches(&mut self, w: &mut Window, cx: &mut Cx) {
        self.picker.mode = None;
        self.picker.branches.reset();
        self.focus_page(w, cx);
        cx.notify()
    }
    pub(crate) fn branch_key(&mut self, key: &Keystroke, w: &mut Window, cx: &mut Cx) -> bool {
        let k = key.key.as_str();
        let Some(picker) = &self.picker.mode else {
            return false;
        };
        if !matches!(
            picker,
            Picker::Branches
                | Picker::BranchActions(_)
                | Picker::WorkingFiles(_)
                | Picker::BranchPrompt(_)
                | Picker::NewBranch
        ) {
            return false;
        }
        if k == "escape" || k == "left" && self.picker.branches.submenu.is_some() {
            if self.picker.branches.submenu.is_some() {
                self.picker.branches.reset()
            } else {
                self.dismiss_branches(w, cx)
            }
            return true;
        }
        if matches!(picker, Picker::BranchPrompt(_) | Picker::NewBranch) {
            if k != "enter" {
                return false;
            }
            let q = self.picker.filter.read(cx).value().trim().to_owned();
            if !q.is_empty() {
                let op = if let Picker::BranchPrompt(p) = picker {
                    p.operation(q)
                } else {
                    Op::Switch(q, true)
                };
                self.act(run(op), w, cx);
            }
            return true;
        }
        if !matches!(
            k,
            "enter" | "down" | "up" | "left" | "right" | "tab" | "home" | "end"
        ) || key.modifiers.platform
        {
            return false;
        }
        self.picker.branches.hover += 1;
        self.picker.branches.hovered = None;
        let child = self.picker.branches.submenu.is_some();
        let (rows, index, scroll) = if let Some((b, i)) = &self.picker.branches.submenu {
            (
                actions(&self.vcs.repo, b),
                *i,
                &self.picker.branches.sub_scroll,
            )
        } else {
            (
                self.branch_rows(cx),
                self.picker.selected,
                &self.picker.results_scroll,
            )
        };
        let n = rows.len();
        if n == 0 {
            return true;
        }
        let i = index.min(n - 1);
        let quick = quick_count(&rows);
        let next = match k {
            "home" => 0,
            "end" => n - 1,
            "up" | "down" => vertical_step(i, n, quick, k == "down"),
            "tab" if key.modifiers.shift => (i + n - 1) % n,
            "tab" => (i + 1) % n,
            "left" if i < quick && quick > 1 => (i + quick - 1) % quick,
            "right" if i < quick && quick > 1 => (i + 1) % quick,
            "left" | "right" if !child && self.picker.filter.read(cx).value().is_empty() => {
                let right = k == "right";
                let e = &rows[i];
                if matches!(&e.kind,Kind::Group(g) if self.picker.branches.folded.contains(g)==right)
                    || right && matches!(e.kind, Kind::Ref(_))
                {
                    self.branch_select(i, false, w, cx);
                    return true;
                }
                if right {
                    if matches!(e.kind, Kind::Group(_)) {
                        (i + 1).min(n - 1)
                    } else {
                        return true;
                    }
                } else {
                    (0..i).rev().find(|j| rows[*j].level < e.level).unwrap_or(i)
                }
            }
            "enter" | "right" if k == "enter" || !child && matches!(rows[i].kind, Kind::Ref(_)) => {
                self.branch_select(i, child, w, cx);
                return true;
            }
            _ => return false,
        };
        scroll.scroll_to_item(visual_row(next, quick));
        if let Some((_, index)) = &mut self.picker.branches.submenu {
            *index = next
        } else {
            self.picker.selected = next
        }
        true
    }
    fn hover_branch(&mut self, i: usize, child: bool, reference: Option<&String>, cx: &mut Cx) {
        if self.picker.branches.hovered.replace((i, child)) == Some((i, child)) {
            return;
        }
        if child {
            if let Some((_, index)) = &mut self.picker.branches.submenu {
                self.picker.branches.hover += 1;
                if *index != i {
                    *index = i;
                    cx.notify()
                }
            }
            return;
        }
        if self.picker.selected == i && self.picker.branches.submenu.is_some() {
            self.picker.branches.hover += 1;
            return;
        }
        if self.picker.branches.submenu.is_none() {
            self.picker.selected = i;
            cx.notify();
        }
        self.picker.branches.hover += 1;
        let version = self.picker.branches.hover;
        let branch = reference.cloned();
        if branch.is_none() && self.picker.branches.submenu.is_none() {
            return;
        }
        // Allow diagonal pointer travel into the flyout across neighboring rows.
        cx.spawn(async move |weak, cx| {
            Timer::after(Duration::from_millis(155)).await;
            let _ = weak.update(cx, |v, cx| {
                if v.picker.branches.hover != version || v.picker.mode != Some(Picker::Branches) {
                    return;
                }
                v.picker.selected = i;
                if let Some(b) = branch {
                    v.picker.branches.open(b)
                } else {
                    v.picker.branches.reset()
                }
                cx.notify();
            });
        })
        .detach()
    }
    fn branch_list(&self, rows: Vec<Entry>, child: bool, limit: f32, cx: &Cx) -> Stateful<Div> {
        let (scroll, selected) = if child {
            (
                &self.picker.branches.sub_scroll,
                self.picker.branches.submenu.as_ref().map_or(0, |(_, i)| *i),
            )
        } else {
            (&self.picker.results_scroll, self.picker.selected)
        };
        let mut list = col()
            .id(("branch-list", child as usize))
            .track_scroll(scroll)
            .max_h(px(limit))
            .overflow_y_scroll()
            .on_scroll_wheel(cx.listener(move |v, _, _, cx| {
                if !child {
                    v.picker.branches.reset();
                    cx.notify()
                }
            }));
        if rows.is_empty() {
            let msg = if !self.status.is_empty() {
                self.status.as_str()
            } else if matches!(self.picker.mode, Some(Picker::WorkingFiles(_)))
                && self.picker.branches.loading
            {
                "Reading changes…"
            } else if matches!(self.picker.mode, Some(Picker::WorkingFiles(_)))
                && self.picker.branches.files.is_empty()
            {
                "No tracked files differ"
            } else {
                "No matches"
            };
            list = list.child(dim(msg.to_owned()).p(px(10.)));
        }
        let quick = quick_count(&rows);
        if quick > 0 {
            let mut bar = row().h(px(ROW)).flex_none().gap(px(4.));
            for (i, e) in rows.iter().take(quick).enumerate() {
                let shortcut = e.detail(cx);
                let label = e.label.clone();
                bar = bar.child(
                    row()
                        .id(("branch-quick", i))
                        .flex_1()
                        .h(px(26.))
                        .justify_center()
                        .gap(px(6.))
                        .rounded(px(7.))
                        .cursor_pointer()
                        .bg(tone(if i == selected { SELECTED } else { RAISED }))
                        .border_1()
                        .border_color(tone(EDGE))
                        .active(|d| d.opacity(0.7))
                        .child(
                            icon(e.icon)
                                .size(px(14.))
                                .when(i == selected, |d| d.text_color(tone(INK))),
                        )
                        .child(label.clone())
                        .when(!shortcut.is_empty(), |d| {
                            d.tooltip(move |w, cx| {
                                Tooltip::new(format!("{label}   {shortcut}")).build(w, cx)
                            })
                        })
                        .on_mouse_move(
                            cx.listener(move |v, _, _, cx| v.hover_branch(i, false, None, cx)),
                        )
                        .on_click(cx.listener(move |v, _, w, cx| {
                            cx.stop_propagation();
                            v.branch_select(i, false, w, cx)
                        })),
                );
            }
            list = list.child(bar);
        }
        for (i, e) in rows.into_iter().enumerate().skip(quick) {
            let group = matches!(e.kind, Kind::Group(_));
            let branch = matches!(e.kind, Kind::Ref(_));
            let current = matches!(&e.kind,Kind::Ref(b) if b==&self.branch);
            let name = if let Kind::Group(g) = &e.kind {
                if self.picker.branches.folded.contains(g) {
                    "chevron-right"
                } else {
                    "chevron-down"
                }
            } else {
                e.icon
            };
            let detail = e.detail(cx);
            let reference = if let Kind::Ref(b) = e.kind {
                Some(b)
            } else {
                None
            };
            let selected = i == selected;
            let item =
                row()
                    .id(("ref-choice", i))
                    .h(px(ROW))
                    .flex_none()
                    .gap(px(8.))
                    .px(px(9.))
                    .pl(px(9. + e.level as f32 * 14.))
                    .rounded(px(7.))
                    .cursor_pointer()
                    .when(e.line && i > 0 && !selected, |d| {
                        d.border_t_1().border_color(tone(EDGE)).rounded_none()
                    })
                    .when(selected, |d| d.bg(tone(SELECTED)))
                    .when(group && e.level == 0, |d| {
                        d.text_color(tone(MUTED)).font_weight(FontWeight::MEDIUM)
                    })
                    .child(
                        icon(name)
                            .size(px(14.))
                            .when(current, |d| d.text_color(tone(WARNING))),
                    )
                    .when(group && e.level > 0, |d| {
                        d.child(icon("folder").size(px(14.)))
                    })
                    .child(div().truncate().flex_1().child(e.label))
                    .when(!detail.is_empty(), |d| {
                        d.child(dim(detail).text_size(px(12.)).max_w(relative(0.35)))
                    })
                    .when(branch, |d| d.child(icon("chevron-right").size(px(12.))))
                    .on_mouse_move(cx.listener(move |v, _, _, cx| {
                        v.hover_branch(i, child, reference.as_ref(), cx)
                    }))
                    .on_click(cx.listener(move |v, _, w, cx| {
                        cx.stop_propagation();
                        v.branch_select(i, child, w, cx)
                    }));
            list = list.child(item);
        }
        list
    }
    pub(super) fn branch_overlay(&self, mode: &Picker, w: &Window, cx: &Cx) -> Div {
        let size = w.viewport_size();
        let width = f32::from(size.width);
        let height = f32::from(size.height);
        let anchor = self
            .picker
            .anchor
            .unwrap_or(self.picker.branches.anchor.get());
        let left = menu_left(f32::from(anchor.x), width);
        let y = f32::from(anchor.y).max(43.);
        let title = match mode {
            Picker::NewBranch => Some("New Branch".to_owned()),
            Picker::BranchPrompt(p) => Some(p.title()),
            Picker::WorkingFiles(b) => Some(format!("Changes since {b}")),
            Picker::BranchActions(b) => Some(b.clone()),
            _ => None,
        };
        let prompt = matches!(mode, Picker::BranchPrompt(_) | Picker::NewBranch);
        let head = if title.is_some() { 72. } else { 44. };
        let rows = if prompt { vec![] } else { self.branch_rows(cx) };
        let quick = quick_count(&rows);
        let limit = (height - 66. - head).min(ROW * 25.);
        let top = y
            .min(
                height
                    - head
                    - (if prompt {
                        0.
                    } else {
                        (visual_row(rows.len(), quick).max(1) as f32 * ROW).min(limit)
                    })
                    - 16.,
            )
            .max(8.);
        let menu = || {
            col()
                .bg(tone(MENU))
                .rounded(px(12.))
                .border_1()
                .border_color(tone(EDGE))
                .shadow_lg()
                .overflow_hidden()
                .occlude()
                .p(px(5.))
        };
        let mut main = menu()
            .w(px(WIDTH))
            .when_some(title, |d, title| {
                d.child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title)
                        .truncate()
                        .px(px(8.))
                        .py(px(5.)),
                )
            })
            .child(
                row()
                    .h(px(36.))
                    .flex_none()
                    .gap(px(7.))
                    .px(px(9.))
                    .mb(px(4.))
                    .border_b_1()
                    .border_color(tone(EDGE))
                    .child(icon(if prompt { "branch" } else { "search" }).size(px(14.)))
                    .child(
                        div().flex_1().child(
                            Input::new(&self.picker.filter)
                                .appearance(false)
                                .bordered(false)
                                .text_size(px(13.)),
                        ),
                    )
                    .when(prompt, |d| d.child(keycap("↵"))),
            );
        if !prompt {
            main = main.child(self.branch_list(rows, false, limit, cx));
        }
        let mut overlay = div()
            .absolute()
            .inset_0()
            .occlude()
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|v, _, w, cx| {
                            cx.stop_propagation();
                            v.dismiss_branches(w, cx)
                        }),
                    )
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|v, _, w, cx| {
                            cx.stop_propagation();
                            v.dismiss_branches(w, cx)
                        }),
                    ),
            )
            .child(div().absolute().left(px(left)).top(px(top)).child(appear(
                cx,
                "branch-menu",
                main,
            )));
        if let Some((b, _)) = &self.picker.branches.submenu {
            let items = actions(&self.vcs.repo, b);
            let h = (items.len() as f32 * ROW + 12.).min(height - 16.);
            let x = if left + WIDTH + SUB + 8. <= width {
                left + WIDTH - 2.
            } else {
                (left - SUB + 2.).max(8.)
            };
            let row_y = top
                + head
                + ROW * visual_row(self.picker.selected, quick) as f32
                + f32::from(self.picker.results_scroll.offset().y);
            let flyout = menu()
                .w(px(SUB))
                .child(self.branch_list(items, true, h - 12., cx));
            overlay = overlay.child(
                div()
                    .absolute()
                    .left(px(x))
                    .top(px(row_y.clamp(8., height - h - 8.)))
                    .child(appear(cx, "branch-actions", flyout)),
            );
        }
        overlay
    }
}

#[cfg(test)]
mod tests {
    use super::{Kind, actions, entries, git};
    #[test]
    fn room_for_adjacent_actions() {
        for width in [800., 900., 1024., 1280.] {
            for anchor in [0., 185., 290., 500., 1270.] {
                let x = super::menu_left(anchor, width);
                assert!(x >= 8. && x + super::WIDTH <= width - 8.);
                assert!(x >= super::SUB + 8. || x + super::WIDTH + super::SUB <= width - 8.);
            }
        }
    }
    #[test]
    fn compact_actions_share_a_single_row_and_keep_their_commands() {
        use super::{A, GitAction, Op, quick_count, vertical_step, visual_row};
        let repo = git::Repo::default();
        let rows = entries(&repo, &Default::default(), "");
        assert_eq!(
            rows.iter().map(|e| e.label.as_str()).collect::<Vec<_>>(),
            [
                "Update",
                "Push",
                "Fetch",
                "New Branch…",
                "New Worktree…",
                "Stash Changes…",
                "Apply Latest Stash…"
            ]
        );
        assert!(matches!(
            rows[0].kind,
            Kind::Quick(A::Git(GitAction::Run(Op::Pull)))
        ));
        assert!(matches!(
            rows[1].kind,
            Kind::Quick(A::Git(GitAction::Run(Op::Push)))
        ));
        assert!(matches!(
            rows[2].kind,
            Kind::Quick(A::Git(GitAction::Execute(Op::Fetch)))
        ));
        let quick = quick_count(&rows);
        assert_eq!(quick, 3);
        for i in 0..quick {
            assert_eq!(visual_row(i, quick), 0);
            assert_eq!(vertical_step(i, rows.len(), quick, true), 3);
            assert_eq!(vertical_step(i, rows.len(), quick, false), rows.len() - 1);
        }
        assert_eq!(visual_row(3, quick), 1);
        assert_eq!(vertical_step(3, rows.len(), quick, false), 0);
        let filtered = entries(&repo, &Default::default(), "push");
        assert_eq!(quick_count(&filtered), 1);
        assert_eq!(filtered[0].label, "Push");
    }
    #[test]
    fn search_reveals_nested_branches_and_keeps_actions_scoped() {
        let repo = git::Repo {
            branch: "main".into(),
            locals: vec!["main".into(), "ui/review".into()],
            tags: vec!["v1".into()],
            ..Default::default()
        };
        let mut menu = super::BranchMenu::default();
        menu.collapse_local();
        let visible = |q| {
            entries(&repo, &menu.folded, q)
                .iter()
                .any(|e| matches!(&e.kind,Kind::Ref(r) if r=="ui/review"))
        };
        assert!(!visible(""));
        assert!(visible("review"));
        menu.folded.remove("Local");
        assert!(
            entries(&repo, &menu.folded, "")
                .iter()
                .any(|e| matches!(&e.kind,Kind::Ref(r) if r=="ui/review"))
        );
        menu.folded.insert("Local/ui".into());
        assert!(
            !entries(&repo, &menu.folded, "")
                .iter()
                .any(|e| matches!(&e.kind,Kind::Ref(r) if r=="ui/review"))
        );
        for b in ["main", "v1"] {
            assert!(!actions(&repo, b).iter().any(|e| e.label == "Delete…"))
        }
        assert!(
            actions(&repo, "ui/review")
                .iter()
                .any(|e| e.label == "Delete…")
        );
    }
}
