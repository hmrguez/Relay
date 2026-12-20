use super::*;
use project::Agent;
use std::path::Component;

pub(super) type Choice = (String, String, CommandId);
fn choice(label: &str, key: &str, a: CommandId) -> Choice {
    (label.into(), key.into(), a)
}
fn toggle(set: &mut HashSet<String>, id: String) {
    if !set.remove(&id) {
        set.insert(id);
    }
}
impl Ide {
    fn prompt(&mut self, db: bool, w: &mut Window, cx: &mut Cx) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: db,
            directories: !db,
            multiple: false,
            prompt: Some(if db { "Connect SQLite" } else { "Open Project" }.into()),
        });
        cx.spawn_in(w, async move |weak, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = weak.update_in(cx, |v, w, cx| {
                    if db {
                        v.connect(path, cx)
                    } else if (!v.ready || path != v.root) && v.save_all(w, cx) {
                        v.load(path, w, cx)
                    }
                    cx.notify()
                });
            }
        })
        .detach();
    }
    pub(super) fn act(&mut self, a: CommandId, w: &mut Window, cx: &mut Cx) {
        if !self.ready && !matches!(a, CommandId::Project | CommandId::Quit) {
            return;
        }
        self.status.clear();
        self.docs.dismiss(cx);
        self.vcs.menu = None;
        if self.picker.take().is_some() {
            self.focus_page(w, cx)
        }
        use CommandId::*;
        if matches!(
            a,
            Panel(_)
                | Db
                | Shell
                | Split
                | Reveal
                | Review
                | CycleFocus(_)
                | Git(G::Toggle | G::Filter(_) | G::CommitFile | G::History(_))
        ) || self
            .zoom
            .is_some_and(|area| area != ui::layout::Area::Workspace)
            && matches!(
                a,
                Open(..)
                    | Usage(..)
                    | Session(_)
                    | New(_)
                    | Back
                    | Forward
                    | Close
                    | Database(_)
                    | Table(_)
                    | Data(D::Open(_) | D::Folder(_) | D::Preview(_) | D::Console)
                    | Git(G::Diff(..))
            )
        {
            self.zoom = None;
        }
        match a {
            Maximize => self.toggle_maximized(w, cx),
            Preferences => self.options_open(w, cx),
            CycleFocus(reverse) => self.cycle_focus(reverse, w, cx),
            Find => w.dispatch_action(Box::new(gpui_component::input::Search), cx),
            Data(a) => self.data_action(a, w, cx),
            Project => self.prompt(false, w, cx),
            Connect => self.prompt(true, w, cx),
            CreateDatabase => {
                let rx = cx.prompt_for_new_path(&self.root, Some("local.sqlite"));
                cx.spawn_in(w, async move |weak, cx| {
                    if let Ok(Ok(Some(path))) = rx.await {
                        let _ = weak.update_in(cx, |v, w, cx| {
                            match database::create(&path) {
                                Ok(()) => {
                                    v.connect(path, cx);
                                    v.focus_page(w, cx);
                                    v.refresh(cx)
                                }
                                Err(e) => v.status = e.to_string(),
                            }
                            cx.notify()
                        });
                    }
                })
                .detach();
            }
            ForgetDatabase(path) => {
                self.settings.databases.retain(|p| p != &path);
                if self.db.as_ref() == Some(&path) {
                    self.db = None;
                    self.tables.clear();
                    self.grid = Default::default();
                    self.writes = false;
                    self.query_id += 1;
                    if self.page == Page::DataSource {
                        self.navigate(true, w, cx);
                        if self.page == Page::DataSource {
                            self.page = Page::Empty
                        }
                    }
                    self.history.retain(|(p, _)| *p != Page::DataSource);
                    self.forward.retain(|(p, _)| *p != Page::DataSource);
                    self.focus_page(w, cx);
                }
                self.persist()
            }
            Usage(path, pos) => match self.buffer(&path, w, cx) {
                Ok(()) => {
                    let pos = to_editor(self.buffers[&path].input.read(cx).text(), pos);
                    self.open(path, Some(pos), w, cx)
                }
                Err(e) => self.status = e.to_string(),
            },
            Pick(mode) => self.pick(mode, w, cx),
            Open(path, pos) => self.open(path, pos, w, cx),

            Toggle(p) => {
                self.tree_index = self
                    .tree
                    .iter()
                    .position(|(path, _, _)| *path == p)
                    .unwrap_or_default();
                w.focus(&self.tree_focus);
                let opening = !self.dirs.remove(&p);
                if opening {
                    self.dirs.insert(p.clone());
                }
                self.refresh_folders(Some(p), opening, cx);
            }
            Reveal => {
                self.panel = crate::Panel::Files;
                w.focus(&self.tree_focus);
                self.reveal(true)
            }
            Collapse => {
                let root_closed = !self.dirs.contains(&self.root);
                self.dirs = HashSet::from([self.root.clone()]);
                self.tree_index = 0;
                self.tree_scroll.scroll_to_item(0);
                w.focus(&self.tree_focus);
                self.refresh_folders(root_closed.then(|| self.root.clone()), root_closed, cx);
            }
            Panel(p) => {
                self.panel = if p == self.panel {
                    crate::Panel::Hidden
                } else {
                    p
                };
                if self.panel == crate::Panel::Files {
                    w.focus(&self.tree_focus)
                } else if self.panel == crate::Panel::Commit {
                    self.git_refresh(false, cx);
                    w.focus(&self.vcs.message.focus_handle(cx));
                } else {
                    // A removed input can still be the window's focused node.
                    // Give the mounted page ownership of the next keystroke.
                    self.focus_page(w, cx)
                }
                if self.panel == crate::Panel::Agents {
                    w.focus(&self.sidebar_focus);
                    self.scan_chats(cx)
                }
            }
            Back => self.navigate(true, w, cx),
            Forward => self.navigate(false, w, cx),
            Close => {
                if !self.save_all(w, cx) {
                    return;
                }
                let closed = self.page.clone();
                if let Page::File(ref path) = closed {
                    self.buffers.remove(path);
                    self.settings.recent.retain(|p| p != path);
                }
                self.history.retain(|x| x.0 != closed);
                self.forward.clear();
                self.page = Page::Empty;
                self.navigate(true, w, cx);
                self.forward.clear();
                self.focus_page(w, cx)
            }
            Save => {
                self.save_all(w, cx);
            }
            CopyDraft(path) => {
                cx.write_to_clipboard(ClipboardItem::new_string(
                    self.buffers[&path].input.read(cx).value().to_string(),
                ));
                self.status = "Draft copied".into()
            }
            Reload(path) => {
                if let Ok(value) = project::read(&path) {
                    let b = self.buffers.get_mut(&path).unwrap();
                    b.original = value.clone();
                    b.stamp = stamp(&path);
                    b.dirty = false;
                    b.input.update(cx, |s, cx| s.set_value(value, w, cx))
                }
            }
            Documentation => self.documentation(cx),
            Definition => self.definition(w, cx),
            FindUsages => self.usages(w, cx),
            Refresh => self.refresh(cx),
            Quit => {
                if self.save_all(w, cx) {
                    cx.quit()
                }
            }
            Shell => {
                self.vcs.visible = false;
                self.show_shell = !self.show_shell;
                if self.show_shell {
                    if let Some(t) = self.shells.get(self.shell) {
                        w.focus(&t.read(cx).focus)
                    } else {
                        self.new_shell(true, w, cx)
                    }
                } else {
                    self.focus_page(w, cx)
                }
            }
            NewShell => self.new_shell(true, w, cx),
            CloseShell(i) => {
                self.shells.remove(i);
                self.shell = self.shell.min(self.shells.len().saturating_sub(1));
                self.show_shell = !self.shells.is_empty();
                self.focus_page(w, cx)
            }
            SelectShell(i) => {
                self.shell = i;
                w.focus(&self.shells[i].read(cx).focus)
            }
            New(agent) => {
                if !self.save_all(w, cx) {
                    return;
                }
                let id = uuid::Uuid::new_v4().to_string();
                let time = project::now();
                self.chats.insert(
                    0,
                    Chat {
                        info: project::Session {
                            id: id.clone(),
                            title: format!("New {} Session", agent.label()),
                            agent,
                            time,
                            created: time,
                        },
                        terminal: None,
                        pending: true,
                    },
                );
                self.show_archived = false;
                self.session(id, w, cx)
            }
            Session(id) => self.session(id, w, cx),
            Filter => self.show_archived = !self.show_archived,
            Pin(id) => {
                toggle(&mut self.settings.pins, id);
                self.sort_chats();
                self.persist()
            }
            Archive(id) => {
                toggle(&mut self.settings.archived, id);
                self.persist()
            }
            Stop(id) => {
                if let Some(c) = self.chats.iter_mut().find(|c| c.info.id == id) {
                    c.terminal = None
                }
                if self.last_agent.as_ref() == Some(&id) {
                    self.split = false
                }
                self.focus_page(w, cx)
            }
            Split => {
                self.split = !self.split_visible();
                if self.split {
                    if !matches!(self.page, Page::File(_) | Page::Review)
                        && self.last_agent.is_some()
                    {
                        if let Some(path) = self.settings.recent.first().cloned() {
                            self.open(path, None, w, cx)
                        } else {
                            self.pick(Picker::Files, w, cx)
                        }
                    } else if self.last_agent.is_none() {
                        self.pick(Picker::Agents, w, cx)
                    }
                } else {
                    self.focus_page(w, cx)
                }
            }
            Attach => {
                if let Page::File(p) = &self.page
                    && let Some(id) = &self.last_agent
                    && let Some(t) = self.terminal(id)
                {
                    let pos = self.buffers[p].input.read(cx).cursor_position();
                    t.read(cx).paste(format!(
                        "@{}:{} ",
                        p.strip_prefix(&self.root).unwrap_or(p).display(),
                        pos.line + 1
                    ));
                    w.focus(&t.read(cx).focus);
                    self.split = true
                } else {
                    self.status = "Open a file and an agent session first".into()
                }
            }
            Git(a) => self.git_action(a, w, cx),
            Review => {
                if !self.save_all(w, cx) {
                    return;
                }
                self.panel = crate::Panel::Commit;
                if matches!(self.page, Page::Agent(_)) {
                    self.split = true
                }
                self.visit(Page::Review, cx);
                self.git_refresh(true, cx);
                self.focus_page(w, cx)
            }
            Db => {
                self.show_db = !self.show_db;
                if self.show_db {
                    w.focus(&self.data_focus)
                } else {
                    self.focus_page(w, cx)
                }
            }
            Database(path) => {
                self.connect(path, cx);
                self.focus_page(w, cx)
            }
            Table(t) => {
                self.sql
                    .update(cx, |s, cx| s.set_value(database::preview(&t), w, cx));
                self.visit(Page::DataSource, cx);
                self.query(cx);
                self.focus_page(w, cx)
            }
            Query => self.query(cx),
            Writes => self.writes = !self.writes,
        }
        cx.notify()
    }
    pub(super) fn pick(&mut self, mode: Picker, w: &mut Window, cx: &mut Cx) {
        if matches!(mode, Picker::Files | Picker::Text) {
            self.refresh(cx)
        }
        let init = match &mode {
            Picker::Name(id) => self.title(id),
            _ => String::new(),
        };
        self.picker_anchor = None;
        self.filter.update(cx, |s, cx| {
            s.set_placeholder(
                match mode {
                    Picker::Agents => "Choose agent…",
                    Picker::Session(_) => "Session actions…",
                    Picker::Sources => "Add data source…",
                    Picker::GitRevision(_) => "Commit actions…",
                    Picker::BranchActions(_) => "Branch actions…",
                    _ => "",
                },
                w,
                cx,
            );
            s.set_value(init, w, cx);
            s.focus(w, cx)
        });
        self.hits.clear();
        self.search_id += 1;
        self.results_scroll = ScrollHandle::new();
        self.selected = 0;
        let git = matches!(mode, Picker::Branches | Picker::Messages);
        self.picker = Some(mode);
        if git {
            self.git_refresh(false, cx)
        }
        cx.notify()
    }
    pub(super) fn search(&mut self, cx: &mut Cx) {
        self.search_id += 1;
        let id = self.search_id;
        let q = self.filter.read(cx).value().to_string();
        let paths = self.files.clone();
        self.hits.clear();
        cx.spawn(async move |weak, cx| {
            Timer::after(Duration::from_millis(180)).await;
            if weak.update(cx, |v, _| v.search_id == id).unwrap_or(false) {
                let hits = cx
                    .background_executor()
                    .spawn(async move { project::search(&paths, &q) })
                    .await;
                let _ = weak.update(cx, |v, cx| {
                    if v.search_id == id {
                        v.hits = hits;
                        cx.notify()
                    }
                });
            }
        })
        .detach()
    }
    pub(super) fn choices(&self, cx: &App) -> Vec<Choice> {
        use CommandId::*;
        let q = self.filter.read(cx).value().trim().to_lowercase();
        let Some(mode) = &self.picker else {
            return vec![];
        };
        let file = |p: &PathBuf| {
            (
                name(p),
                p.strip_prefix(&self.root)
                    .unwrap_or(p)
                    .parent()
                    .unwrap_or(Path::new(""))
                    .display()
                    .to_string(),
                Open(p.clone(), None),
            )
        };
        let mut choices = match mode {
            Picker::Files => {
                if q.is_empty() {
                    return self
                        .settings
                        .recent
                        .iter()
                        .chain(
                            self.files
                                .iter()
                                .filter(|p| !self.settings.recent.contains(p)),
                        )
                        .take(60)
                        .map(file)
                        .collect();
                }
                let mut hits = self
                    .files
                    .iter()
                    .filter_map(|p| {
                        project::fuzzy(
                            &p.strip_prefix(&self.root).unwrap_or(p).to_string_lossy(),
                            &q,
                        )
                        .map(|score| (score, p))
                    })
                    .collect::<Vec<_>>();
                hits.sort();
                return hits.into_iter().take(100).map(|(_, p)| file(p)).collect();
            }
            Picker::Text => {
                return self
                    .hits
                    .iter()
                    .map(|(p, line, s)| {
                        (
                            s.clone(),
                            format!("{}:{}", name(p), line + 1),
                            Open(p.clone(), Some(Position::new(*line as u32, 0))),
                        )
                    })
                    .collect();
            }
            Picker::Usages => self
                .usages
                .iter()
                .map(|(p, pos)| {
                    let file = p
                        .strip_prefix(&self.root)
                        .unwrap_or(p)
                        .display()
                        .to_string();
                    (
                        file,
                        format!("{}:{}", pos.line + 1, pos.character + 1),
                        Usage(p.clone(), *pos),
                    )
                })
                .collect(),
            Picker::Recent => self.settings.recent.iter().map(file).collect(),
            Picker::Agents => vec![
                choice("Codex", "New Session", New(Agent::Codex)),
                choice("Claude Code", "New Session", New(Agent::Claude)),
            ],
            Picker::Sessions => self
                .chats
                .iter()
                .map(|c| {
                    (
                        self.title(&c.info.id),
                        c.info.agent.label().into(),
                        Session(c.info.id.clone()),
                    )
                })
                .collect(),
            Picker::Session(id) => {
                let mut rows = vec![
                    choice("Rename…", "", Pick(Picker::Name(id.clone()))),
                    choice(
                        if self.settings.pins.contains(id) {
                            "Unpin"
                        } else {
                            "Pin to top"
                        },
                        "",
                        Pin(id.clone()),
                    ),
                    choice(
                        if self.settings.archived.contains(id) {
                            "Restore session"
                        } else {
                            "Archive in Relay"
                        },
                        "",
                        Archive(id.clone()),
                    ),
                ];
                if self.terminal(id).is_some() {
                    rows.push(choice("Stop terminal", "", Stop(id.clone())))
                }
                rows
            }
            Picker::Conflict(p) => vec![
                choice("Copy my draft to clipboard", "", CopyDraft(p.clone())),
                choice(
                    "Discard my draft and reload from disk",
                    "",
                    Reload(p.clone()),
                ),
            ],
            Picker::Sources => vec![
                choice(
                    "PostgreSQL",
                    "Data Source",
                    Data(D::Form(sources::Kind::Postgres, None)),
                ),
                choice(
                    "Amazon S3",
                    "S3-compatible",
                    Data(D::Form(sources::Kind::S3, None)),
                ),
                choice("SQLite…", "Open File", Connect),
                choice("New SQLite Database…", "", CreateDatabase),
            ],
            Picker::GitRevision(hash) => {
                use git::Operation as Op;
                vec![
                    choice(
                        "Copy Revision Number",
                        &hash[..8],
                        Git(G::Copy(hash.clone())),
                    ),
                    choice(
                        "Show History up to Here",
                        "",
                        Git(G::Filter(git::Filter {
                            branch: hash.clone(),
                            ..Default::default()
                        })),
                    ),
                    choice(
                        "Checkout Revision…",
                        "Detached HEAD",
                        Git(G::Run(Op::Detach(hash.clone()))),
                    ),
                    choice(
                        "Cherry-Pick…",
                        "",
                        Git(G::Run(Op::CherryPick(hash.clone()))),
                    ),
                    choice("Revert Commit…", "", Git(G::Run(Op::Revert(hash.clone())))),
                ]
            }
            Picker::BranchActions(b) => vec![
                choice("Checkout…", b, Git(G::Run(self.vcs.repo.checkout(b)))),
                choice(
                    "Show in Git Log",
                    b,
                    Git(G::Filter(git::Filter {
                        branch: b.clone(),
                        ..Default::default()
                    })),
                ),
                choice(
                    "Merge into Current…",
                    b,
                    Git(G::Run(git::Operation::Merge(b.clone()))),
                ),
                choice("Copy Name", b, Git(G::Copy(b.clone()))),
            ],
            Picker::Branches => {
                use git::Operation as Op;
                let mut a = vec![
                    choice("New Branch…", "", Pick(Picker::NewBranch)),
                    choice("Commit…", "", Panel(crate::Panel::Commit)),
                    choice("Review Changes", "", Review),
                    choice("Git Log", "", Git(G::Filter(Default::default()))),
                    choice("Fetch", "", Git(G::Execute(Op::Fetch))),
                    choice("Stash Changes…", "", Git(G::Run(Op::Stash))),
                    choice("Apply Latest Stash…", "", Git(G::Run(Op::Apply))),
                    choice("Pull…", "", Git(G::Run(Op::Pull))),
                    choice("Push…", "", Git(G::Run(Op::Push))),
                ];
                for b in &self.vcs.repo.branches {
                    if b != &self.branch {
                        a.push(choice(
                            b,
                            "Checkout",
                            Pick(Picker::BranchActions(b.clone())),
                        ))
                    }
                }
                a
            }
            Picker::Messages => self
                .vcs
                .log
                .iter()
                .map(|r| {
                    choice(
                        &r.subject,
                        &r.author,
                        Git(G::Message(
                            format!("{}\n\n{}", r.subject, r.body).trim().into(),
                        )),
                    )
                })
                .collect(),
            Picker::GitFilter(label) => {
                let mut a = vec![choice(
                    "Clear filters",
                    "",
                    Git(G::Filter(Default::default())),
                )];
                let mut entries = match *label {
                    "Branch" => self.vcs.repo.branches.clone(),
                    "User" => self.vcs.log.iter().map(|r| r.author.clone()).collect(),
                    _ => vec![
                        "1 day ago".into(),
                        "1 week ago".into(),
                        "1 month ago".into(),
                        "1 year ago".into(),
                    ],
                };
                entries.sort();
                entries.dedup();
                for entry in entries {
                    let mut f = self.vcs.filter.clone();
                    match *label {
                        "Branch" => {
                            f.branch = entry.clone();
                            f.lines = None
                        }
                        "User" => f.author = entry.clone(),
                        _ => f.since = entry.clone(),
                    }
                    a.push(choice(&entry, label, Git(G::Filter(f))))
                }
                a
            }
            Picker::Actions => preferences::SHORTCUTS
                .iter()
                .filter(|s| {
                    !s.id.ends_with("_alt")
                        && s.id != "shell"
                        && s.id != "actions"
                        && !matches!(s.action, Quit | Query | Git(G::Commit(_)))
                })
                .map(|s| {
                    (
                        s.name.to_owned(),
                        preferences::hint(&s.action, cx),
                        s.action.clone(),
                    )
                })
                .collect(),
            _ => vec![],
        };
        if matches!(mode, Picker::Branches) {
            for (_, key, a) in &mut choices {
                if key != "Checkout" {
                    *key = preferences::hint(
                        if matches!(a, Git(G::Filter(_))) {
                            &Git(G::Toggle)
                        } else {
                            a
                        },
                        cx,
                    );
                }
            }
        }
        choices.retain(|(title, _, _)| project::fuzzy(title, &q).is_some());
        choices
    }
    fn confirm(&mut self, w: &mut Window, cx: &mut Cx) {
        let q = self.filter.read(cx).value().trim().to_string();
        match self.picker.clone() {
            Some(Picker::NewBranch) if !q.is_empty() => {
                self.act(
                    CommandId::Git(G::Run(git::Operation::Switch(q, true))),
                    w,
                    cx,
                );
                return;
            }
            Some(Picker::Name(id)) if !q.is_empty() => {
                self.settings.names.insert(id, q);
                self.persist()
            }
            Some(Picker::Line) => {
                let mut fields = q
                    .split(':')
                    .map(|s| s.parse::<u32>().unwrap_or(1).saturating_sub(1));
                self.jump(
                    Position::new(fields.next().unwrap_or(0), fields.next().unwrap_or(0)),
                    w,
                    cx,
                )
            }
            Some(Picker::NewFile) if !q.is_empty() => {
                let p = self.root.join(&q);
                if !Path::new(&q)
                    .components()
                    .all(|c| matches!(c, Component::Normal(_)))
                    || !p
                        .parent()
                        .unwrap()
                        .canonicalize()
                        .is_ok_and(|r| r.starts_with(&self.root))
                {
                    self.status = "Choose an existing folder inside the project".into();
                    cx.notify();
                    return;
                }
                if let Err(e) = fs::File::create_new(&p) {
                    self.status = e.to_string();
                    cx.notify();
                    return;
                }
                self.refresh(cx);
                self.open(p, None, w, cx)
            }
            _ => {
                if let Some((_, _, a)) = self.choices(cx).get(self.selected) {
                    self.act(a.clone(), w, cx)
                }
                return;
            }
        }
        self.picker = None;
        self.focus_page(w, cx);
        cx.notify()
    }
    pub(super) fn modifiers(&mut self, e: &ModifiersChangedEvent, w: &mut Window, cx: &mut Cx) {
        // Refresh the hover hit-test even when Command changes under a stationary mouse.
        if self.command_held != e.modifiers.platform {
            self.command_held = e.modifiers.platform;
            if matches!(self.page, Page::File(_))
                && self.picker.is_none()
                && !self.options.open
                && self.drag.is_none()
            {
                if self.command_held {
                    self.docs.dismiss(cx);
                }
                // AppKit doesn't emit mouseMoved for modifier-only changes.
                #[cfg(target_os = "macos")]
                unsafe {
                    relay_refresh_pointer(self.command_held)
                }
            }
        }
        if self.options.open
            || self.data.form.is_some()
            || cx.global::<Preferences>().disable_double_shift
        {
            self.last_shift = None;
            return;
        }
        if e.modifiers.shift
            && !self.shift
            && !e.modifiers.platform
            && !e.modifiers.alt
            && !e.modifiers.control
        {
            if self
                .last_shift
                .is_some_and(|t| t.elapsed() < Duration::from_millis(380))
            {
                self.pick(Picker::Files, w, cx);
                self.last_shift = None
            } else {
                self.last_shift = Some(Instant::now())
            }
        }
        self.shift = e.modifiers.shift
    }
    fn cycle_focus(&self, reverse: bool, w: &mut Window, cx: &App) {
        let mut panes = vec![(self.toolbar_focus.clone(), None)];
        if self.panel != Panel::Hidden {
            let target = match self.panel {
                Panel::Commit => Some(self.vcs.message.focus_handle(cx)),
                Panel::Files => Some(self.tree_focus.clone()),
                _ => None,
            };
            panes.push((self.sidebar_focus.clone(), target));
        }
        let page = self.page_handle(cx);
        panes.push((self.workspace_focus.clone(), Some(page)));
        if self.split_visible()
            && let Some(t) = self.last_agent.as_deref().and_then(|id| self.terminal(id))
        {
            let f = t.read(cx).focus.clone();
            panes.push((self.split_focus.clone(), Some(f)));
        }
        if self.show_db {
            panes.push((self.data_focus.clone(), None));
        }
        if self.vcs.visible {
            panes.push((self.vcs.log_focus.clone(), Some(self.vcs.log_focus.clone())));
        } else if self.show_shell
            && let Some(t) = self.shells.get(self.shell)
        {
            let f = t.read(cx).focus.clone();
            panes.push((self.shell_focus.clone(), Some(f)));
        }
        let current = panes
            .iter()
            .position(|(f, _)| f.is_focused(w))
            .or_else(|| panes.iter().position(|(f, _)| f.contains_focused(w, cx)));
        let n = panes.len();
        let next = current.map_or(0, |i| {
            if reverse {
                (i + n - 1) % n
            } else {
                (i + 1) % n
            }
        });
        let (group, target) = &panes[next];
        w.focus(target.as_ref().unwrap_or(group));
        if target.is_none() {
            w.focus_next();
        }
    }

    pub(super) fn keys(&mut self, key: &Keystroke, w: &mut Window, cx: &mut Cx) {
        self.last_shift = None;
        if self.docs.key(key, cx) {
            cx.stop_propagation();
            w.prevent_default();
            return;
        }
        if self.options.open {
            return self.options_key(key, w, cx);
        }
        let k = key.key.as_str();
        let m = key.modifiers;
        if let Some(form) = &self.data.form {
            match k {
                "escape" => self.act(CommandId::Data(D::Cancel), w, cx),
                "enter"
                    if m.platform
                        || form.fields.iter().any(|f| f.focus_handle(cx).is_focused(w)) =>
                {
                    self.act(CommandId::Data(D::Save(false)), w, cx)
                }
                "tab" => {
                    if m.shift {
                        w.focus_prev()
                    } else {
                        w.focus_next()
                    }
                    if !form.focus.contains_focused(w, cx) {
                        if m.shift {
                            w.focus(&form.save);
                        } else {
                            w.focus(&form.close)
                        }
                    }
                }
                _ => return,
            }
        } else if self.vcs.menu.is_some() {
            let items = self.vcs.menu_items();
            match k {
                "down" => self.vcs.menu_index = (self.vcs.menu_index + 1) % items.len(),
                "up" => self.vcs.menu_index = (self.vcs.menu_index + items.len() - 1) % items.len(),
                "enter" => self.act(items[self.vcs.menu_index].1.clone(), w, cx),
                _ => self.vcs.menu = None,
            }
            cx.notify()
        } else if self.picker.is_none()
            && let Some(a) = self.shortcut(key, w, cx)
        {
            self.act(a, w, cx)
        } else if k == "tab"
            && self.picker.is_none()
            && self.panel == Panel::Commit
            && self.vcs.message.focus_handle(cx).is_focused(w)
        {
            if m.shift {
                w.focus_prev()
            } else {
                w.focus_next()
            }
        } else if k == "tab"
            && self.picker.is_none()
            && let Some(t) = self
                .shells
                .iter()
                .chain(self.chats.iter().filter_map(|c| c.terminal.as_ref()))
                .find(|t| t.read(cx).focus.is_focused(w))
        {
            t.read(cx).send_tab(m.shift)
        } else if self.picker.is_none()
            && self.page == Page::Review
            && self.workspace_focus.is_focused(w)
            && !m.modified()
            && matches!(
                k,
                "up" | "down" | "left" | "right" | "pageup" | "pagedown" | "home" | "end"
            )
        {
            self.vcs.pan_review(k);
            cx.notify()
        } else if self.vcs.visible
            && !self.vcs.console
            && self.vcs.log_focus.is_focused(w)
            && matches!(k, "up" | "down" | "enter")
            && !m.platform
        {
            let indices = self.vcs.matching(cx);
            let current = indices.iter().position(|i| Some(*i) == self.vcs.selected);
            if k == "enter" {
                if let (Some(row), Some(c)) = (self.vcs.current(), self.vcs.files.first()) {
                    self.git_action(G::Diff(c.path.clone(), Some(row.hash.clone())), w, cx)
                }
            } else {
                let p = current.map_or(0, |i| {
                    if k == "up" {
                        i.saturating_sub(1)
                    } else {
                        (i + 1).min(indices.len() - 1)
                    }
                });
                if let Some(i) = indices.get(p) {
                    self.vcs.log_scroll.scroll_to_item(p);
                    self.git_action(G::Select(*i), w, cx)
                }
            }
            cx.notify()
        } else if self.picker.is_none()
            && self.tree_focus.is_focused(w)
            && !m.platform
            && !m.control
            && !m.alt
            && !self.tree.is_empty()
        {
            self.tree_index = self.tree_index.min(self.tree.len() - 1);
            let (path, _, dir) = self.tree[self.tree_index].clone();
            match k {
                "escape" => self.focus_page(w, cx),
                "down" => self.tree_index = (self.tree_index + 1).min(self.tree.len() - 1),
                "up" => self.tree_index = self.tree_index.saturating_sub(1),
                "enter" if !dir => self.open(path, None, w, cx),
                "right" if dir && self.dirs.contains(&path) => {
                    if self
                        .tree
                        .get(self.tree_index + 1)
                        .is_some_and(|(child, _, _)| child.parent() == Some(&path))
                    {
                        self.tree_index += 1
                    }
                }
                "left" if !self.dirs.contains(&path) => {
                    if let Some(i) = self
                        .tree
                        .iter()
                        .position(|(p, _, _)| path.parent() == Some(p))
                    {
                        self.tree_index = i
                    }
                }
                "enter" | "left" | "right" if dir => self.act(CommandId::Toggle(path), w, cx),
                _ => return,
            }
            self.tree_scroll.scroll_to_item(self.tree_index);
            cx.notify()
        } else if self.picker.is_some() && !m.platform {
            match k {
                "escape" => {
                    self.picker = None;
                    self.focus_page(w, cx)
                }
                "tab" if m.shift => self.selected = self.selected.saturating_sub(1),
                "down" | "tab" => {
                    self.selected =
                        (self.selected + 1).min(self.choices(cx).len().saturating_sub(1))
                }
                "up" => self.selected = self.selected.saturating_sub(1),
                "enter" => self.confirm(w, cx),
                _ => return,
            }
            self.results_scroll.scroll_to_item(self.selected);
            cx.notify()
        } else {
            if k == "escape" && self.page == Page::Review && self.workspace_focus.is_focused(w) {
                self.act(CommandId::Back, w, cx)
            } else if self.picker.is_some()
                && let Some(a) = self.shortcut(key, w, cx)
            {
                self.act(a, w, cx)
            } else if preferences::chord(key) != "cmd-f" {
                return;
            }
        }
        cx.stop_propagation();
        w.prevent_default()
    }
}
