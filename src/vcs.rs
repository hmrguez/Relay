use super::*;
use git::{Change, Commit, Diff, Filter, Operation as Op, Repo};
#[derive(Clone, PartialEq)]
pub enum G {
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
    pub expanded: bool,
    pub x: f32,
    pub menu: Option<Point<Pixels>>,
    pub menu_index: usize,
    pub range: (usize, usize),
    pub error: String,
    pub log_focus: FocusHandle,
    pub log_scroll: ScrollHandle,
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
        for field in [&search, &branch_search, &message] {
            cx.subscribe(field, |_, _, _: &InputEvent, cx| cx.notify())
                .detach()
        }
        Self {
            repo: Default::default(),
            log: vec![],
            files: vec![],
            selected: None,
            filter: Default::default(),
            visible: false,
            console: false,
            branches: true,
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
            expanded: false,
            x: 0.,
            menu: None,
            menu_index: 0,
            range: (1, 1),
            error: String::new(),
            log_focus: cx.focus_handle(),
            log_scroll: ScrollHandle::new(),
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
        self.x = (self.x + dx).clamp(0., (self.diff.max_width as f32 * 8. - 80.).max(0.));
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
    pub fn fit_review(&self, height: f32) {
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
    pub fn matching(&self, cx: &App) -> Vec<usize> {
        let q = self.search.read(cx).value().to_lowercase();
        self.log
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                q.is_empty()
                    || r.subject.to_lowercase().contains(&q)
                    || r.hash.starts_with(&q)
                    || r.author.to_lowercase().contains(&q)
                    || r.body.to_lowercase().contains(&q)
            })
            .map(|(i, _)| i)
            .collect()
    }
    pub fn menu_items(&self) -> Vec<(String, CommandId)> {
        use CommandId as A;
        let (a, b) = self.range;
        vec![
            ("Commit File…".into(), A::Git(G::CommitFile)),
            ("Show Diff".into(), A::Git(G::FileDiff)),
            ("Show History".into(), A::Git(G::History(false))),
            (
                format!("Show History for Selection  ·  {a}–{b}"),
                A::Git(G::History(true)),
            ),
            ("Annotate with Git Blame".into(), A::Git(G::Blame)),
            ("Show Git Log".into(), A::Git(G::Filter(Default::default()))),
            ("Branches…".into(), A::Pick(Picker::Branches)),
        ]
    }
}
impl Ide {
    fn git_file(&self) -> Option<String> {
        if let Page::File(p) = &self.page {
            Some(p.strip_prefix(&self.root).ok()?.to_str()?.into())
        } else {
            None
        }
    }
    pub fn git_refresh(&mut self, review: bool, cx: &mut Cx) {
        let root = self.root.clone();
        let id = self.load_id;
        self.vcs.version += 1;
        let version = self.vcs.version;
        let f = self.vcs.filter.clone();
        let load = self.vcs.visible || self.picker == Some(Picker::Messages);
        let task = cx.background_executor().spawn(async move {
            let repo = git::status(&root);
            let log = (load && repo.is_ok()).then(|| git::log(&root, &f));
            (repo, log)
        });
        cx.spawn(async move |weak, cx| {
            let (repo, log) = task.await;
            let _ = weak.update(cx, |v, cx| {
                if v.load_id != id || v.vcs.version != version {
                    return;
                }
                let g = &mut v.vcs;
                g.error.clear();
                match repo {
                    Ok(repo) => {
                        g.checked
                            .retain(|p| repo.changes.iter().any(|c| &c.path == p));
                        v.branch = repo.branch.clone();
                        g.repo = repo;
                    }
                    Err(e) => g.error = e.to_string(),
                }
                if let Some(log) = log {
                    let selected = g.current().map(|r| r.hash.clone());
                    g.log = log.unwrap_or_else(|e| {
                        g.error = e.to_string();
                        vec![]
                    });
                    g.selected = selected.and_then(|h| g.log.iter().position(|r| r.hash == h));
                    if g.selected.is_none() {
                        g.files.clear();
                        g.details += 1;
                    }
                }
                if review {
                    if let Some(c) = g.repo.changes.first().cloned() {
                        v.show_diff(c.path, None, cx)
                    } else {
                        g.diff_id += 1;
                        g.diff = Arc::new(Diff {
                            message: if g.error.is_empty() {
                                "No changes".into()
                            } else {
                                g.error.clone()
                            },
                            ..Default::default()
                        });
                    }
                }
                cx.notify()
            });
        })
        .detach()
    }
    pub(super) fn refresh_diff_colors(&mut self, cx: &mut Cx) {
        if !self.vcs.diff.path.is_empty() {
            self.load_diff(
                self.vcs.diff.path.clone(),
                self.vcs.revision.clone(),
                true,
                cx,
            )
        }
    }
    fn show_diff(&mut self, path: String, hash: Option<String>, cx: &mut Cx) {
        self.visit(Page::Review, cx);
        self.load_diff(path, hash.map(git::Revision::Commit), false, cx)
    }
    fn load_diff(
        &mut self,
        path: String,
        hash: Option<git::Revision>,
        preserve: bool,
        cx: &mut Cx,
    ) {
        self.vcs.revision = hash.clone();
        self.vcs.diff_id += 1;
        let id = (self.load_id, self.vcs.diff_id);
        let root = self.root.clone();
        let p = path.clone();
        if !preserve {
            self.vcs.diff = Arc::new(Diff {
                path: p.clone(),
                message: "Reading changes…".into(),
                ..Default::default()
            });
        }
        let theme = Theme::global(cx).highlight_theme.clone();
        let task = cx
            .background_executor()
            .spawn(async move { git::diff(&root, &path, hash.as_ref(), &theme) });
        cx.spawn(async move |weak, cx| {
            let result = task.await;
            let _ = weak.update(cx, |v, cx| {
                if id != (v.load_id, v.vcs.diff_id) {
                    return;
                }
                let d = result.unwrap_or_else(|e| Diff {
                    path: p,
                    message: e.to_string(),
                    ..Default::default()
                });
                if !preserve {
                    v.vcs.scroll = Default::default();
                    v.vcs.hunk = 0;
                    v.vcs.x = 0.;
                }
                v.vcs.diff = Arc::new(d);
                if !preserve {
                    v.vcs.scroll_hunk();
                } else {
                    v.vcs.hunk = v.vcs.hunk.min(v.vcs.diff.hunks.len().saturating_sub(1))
                }
                cx.notify()
            });
        })
        .detach()
    }
    fn select_commit(&mut self, i: usize, cx: &mut Cx) {
        let Some(row) = self.vcs.log.get(i) else {
            return;
        };
        let h = row.hash.clone();
        let root = self.root.clone();
        self.vcs.selected = Some(i);
        self.vcs.files.clear();
        self.vcs.details += 1;
        let id = (self.load_id, self.vcs.details);
        let task = cx
            .background_executor()
            .spawn(async move { git::files(&root, &h) });
        cx.spawn(async move |weak, cx| {
            let result = task.await;
            let _ = weak.update(cx, |v, cx| {
                if id == (v.load_id, v.vcs.details) {
                    v.vcs.files = result.unwrap_or_else(|e| {
                        v.status = e.to_string();
                        vec![]
                    });
                    cx.notify()
                }
            });
        })
        .detach()
    }
    fn execute_git(&mut self, op: Op, w: &mut Window, cx: &mut Cx) {
        if self.vcs.busy {
            return;
        }
        if self.buffers.values().any(|b| b.dirty) && !matches!(op, Op::Fetch | Op::Push) {
            self.status = "Save editor changes before modifying Git".into();
            return;
        }
        let root = self.root.clone();
        let id = self.load_id;
        self.vcs.busy = true;
        let title = op.label();
        self.status = format!("{title}…");
        let commit = matches!(op, Op::Commit { .. });
        let task = cx
            .background_executor()
            .spawn(async move { git::run(&root, &op) });
        cx.spawn_in(w, async move |weak, cx| {
            let result = task.await;
            let _ = weak.update_in(cx, |v, w, cx| {
                if id != v.load_id {
                    return;
                }
                let g = &mut v.vcs;
                g.busy = false;
                let ok = result.is_ok();
                let output = result.unwrap_or_else(|e| e.to_string());
                if !ok || output.contains("Push failed:") {
                    v.zoom = None;
                    g.visible = true;
                    g.console = true;
                    v.show_shell = false
                }
                if ok && commit {
                    g.amend = false;
                    g.message.update(cx, |s, cx| s.set_value("", w, cx));
                    g.checked.clear()
                }
                g.output = format!("> {title}\n{}\n\n{}", output.trim(), g.output)
                    .chars()
                    .take(50000)
                    .collect();
                v.status = if ok {
                    format!("{title} · Done")
                } else {
                    output
                };
                v.reload_clean(w, cx);
                v.refresh(cx);
                v.git_refresh(
                    commit && ok && v.page == Page::Review && v.vcs.revision.is_none(),
                    cx,
                );
                cx.notify()
            });
        })
        .detach()
    }
    pub fn git_action(&mut self, a: G, w: &mut Window, cx: &mut Cx) {
        use G::*;
        let g = &mut self.vcs;
        match a {
            Toggle => {
                g.visible = !g.visible;
                g.console = false;
                self.show_shell = false;
                if g.visible {
                    w.focus(&g.log_focus);
                    self.git_refresh(false, cx)
                } else {
                    self.focus_page(w, cx)
                }
            }
            Refresh => self.git_refresh(false, cx),
            Console(on) => {
                g.console = on;
                if !on {
                    w.focus(&g.log_focus)
                }
            }
            Branches => g.branches = !g.branches,
            More => {
                g.filter.limit = g.log.len() + 500;
                self.git_refresh(false, cx)
            }
            Filter(f) => {
                g.visible = true;
                g.console = false;
                self.show_shell = false;
                g.filter = f;
                g.selected = None;
                g.files.clear();
                g.log_scroll = ScrollHandle::new();
                w.focus(&g.log_focus);
                self.git_refresh(false, cx)
            }
            Select(i) => {
                w.focus(&g.log_focus);
                self.select_commit(i, cx)
            }
            CompareFile(path, base) => {
                self.visit(Page::Review, cx);
                self.load_diff(path, Some(git::Revision::Against(base)), false, cx);
                self.focus_page(w, cx)
            }
            Diff(p, h) => {
                self.show_diff(p, h, cx);
                self.focus_page(w, cx)
            }
            Expand => {
                g.expanded = !g.expanded;
                g.scroll_hunk()
            }
            ToggleDiff(on) => {
                g.unified = on;
                g.x = 0.;
                g.scroll_hunk()
            }
            CommitFile => {
                if let Some(p) = self.git_file()
                    && self.save_all(w, cx)
                {
                    self.panel = Panel::Commit;
                    self.vcs.checked = HashSet::from([p]);
                    self.git_refresh(false, cx);
                    w.focus(&self.vcs.message.focus_handle(cx));
                }
            }
            Next(next) => {
                let n = g.diff.hunks.len();
                if n > 0 {
                    g.hunk = (g.hunk + if next { 1 } else { n - 1 }) % n;
                    g.scroll_hunk()
                }
            }
            Check(p) => {
                if !g.checked.remove(&p) {
                    g.checked.insert(p);
                }
            }
            Fold(new) => g.folded[new as usize] ^= true,
            Group(new) => {
                let paths = g
                    .repo
                    .changes
                    .iter()
                    .filter(|c| (c.code == "??") == new)
                    .map(|c| c.path.clone())
                    .collect::<Vec<_>>();
                if paths.iter().all(|p| g.checked.contains(p)) {
                    for p in paths {
                        g.checked.remove(&p);
                    }
                } else {
                    g.checked.extend(paths)
                }
            }
            Amend => {
                g.amend = !g.amend;
                let message = if g.amend {
                    g.draft = g.message.read(cx).value().into();
                    g.repo.last.clone()
                } else {
                    g.draft.clone()
                };
                self.git_action(Message(message), w, cx)
            }
            Message(s) => g.message.update(cx, |m, cx| {
                m.set_value(s, w, cx);
                m.focus(w, cx)
            }),
            Commit(push) => {
                if g.busy {
                    return;
                }
                if g.checked.is_empty() && !g.amend {
                    self.status = "Select files to commit".into();
                    return;
                }
                if g.message.read(cx).value().trim().is_empty() {
                    w.focus(&g.message.focus_handle(cx));
                    self.status = "Enter a commit message".into();
                    return;
                }
                let op = Op::Commit {
                    paths: g.checked.iter().cloned().collect(),
                    msg: g.message.read(cx).value().to_string(),
                    amend: g.amend,
                    push,
                };
                if push || g.amend {
                    self.git_action(Run(op), w, cx)
                } else {
                    self.execute_git(op, w, cx)
                }
            }
            Run(op) => {
                let label = op.label();
                let id = self.load_id;
                let rx = w.prompt(
                    PromptLevel::Warning,
                    &format!("{label}?"),
                    Some(&format!("{} · {}", name(&self.root), self.branch)),
                    &["Cancel", "Continue"],
                    cx,
                );
                cx.spawn_in(w, async move |weak, cx| {
                    if rx.await == Ok(1) {
                        let _ = weak.update_in(cx, |v, w, cx| {
                            if v.load_id == id {
                                v.act(CommandId::Git(Execute(op)), w, cx)
                            }
                        });
                    }
                })
                .detach()
            }
            Execute(op) => self.execute_git(op, w, cx),
            CloseMenu => g.menu = None,
            Menu(anchor) => {
                let Page::File(p) = &self.page else { return };
                let field = &self.buffers[p].input;
                let (range, pos) = field.update(cx, |s, cx| {
                    let r = s.selected_text_range(false, w, cx).unwrap().range;
                    let t = s.text();
                    let a = t.offset_to_position(t.offset_utf16_to_offset(r.start));
                    let b = t.offset_to_position(t.offset_utf16_to_offset(r.end));
                    let end = if b.character == 0 && b.line > a.line {
                        b.line
                    } else {
                        b.line + 1
                    };
                    let bounds = s.bounds_for_range(
                        r,
                        Bounds::new(self.editor_origin, Default::default()),
                        w,
                        cx,
                    );
                    (
                        (a.line as usize + 1, end as usize),
                        bounds.map(|b| b.bottom_left()),
                    )
                });
                g.range = range;
                g.menu_index = 0;
                g.menu = Some(anchor.or(pos).unwrap_or(w.mouse_position()))
            }
            History(lines) => {
                if let Some(p) = self.git_file() {
                    let filter = git::Filter {
                        file: Some(p),
                        lines: lines.then_some(self.vcs.range),
                        ..Default::default()
                    };
                    self.git_action(Filter(filter), w, cx)
                }
            }
            Blame => {
                let Some(p) = self.git_file() else { return };
                let root = self.root.clone();
                let id = self.load_id;
                let range = self.vcs.range;
                self.vcs.visible = true;
                self.show_shell = false;
                self.vcs.console = true;
                let task = cx
                    .background_executor()
                    .spawn(async move { git::blame(&root, &p, range) });
                cx.spawn(async move |weak, cx| {
                    let text = task.await.unwrap_or_else(|e| e.to_string());
                    let _ = weak.update(cx, |v, cx| {
                        if id == v.load_id {
                            v.vcs.output = format!(
                                "Git Blame · lines {}–{}\n{text}\n{}",
                                range.0, range.1, v.vcs.output
                            );
                            cx.notify()
                        }
                    });
                })
                .detach()
            }
            FileDiff => {
                if let Some(p) = self.git_file() {
                    self.show_diff(p, None, cx)
                }
            }
            Copy(s) => cx.write_to_clipboard(ClipboardItem::new_string(s)),
        }
    }
}
