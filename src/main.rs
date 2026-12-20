mod connections;
use connections::D;
mod sources;
mod vcs;
use vcs::G;
mod database;
mod git;
mod language;
mod menu;
mod navigation;
mod palette;
mod preferences;
use preferences::Preferences;
mod project;
mod terminal;
mod ui;

use gpui::{prelude::*, *};
use gpui_component::{
    Root, Theme, ThemeMode,
    input::{InputEvent, InputState, Position, RopeExt},
};
use project::{Agent, Session, Settings, name};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    rc::Rc,
    sync::{Arc, mpsc},
    time::{Duration, Instant, SystemTime},
};
use terminal::Terminal;

type Cx<'a> = Context<'a, Ide>;
type TreeEntry = (PathBuf, usize, bool);
type Field = Entity<InputState>;
#[derive(Clone, Copy, PartialEq, Eq)]
enum Panel {
    Commit,
    Files,
    Agents,
    Hidden,
}
#[derive(Clone, PartialEq, Eq)]
enum Page {
    Empty,
    File(PathBuf),
    Agent(String),
    DataSource,
    Review,
}
#[derive(Clone, PartialEq, Eq)]
enum Picker {
    Sources,
    Files,
    Recent,
    Text,
    Usages,
    Line,
    Sessions,
    Name(String),
    NewFile,
    Actions,
    Agents,
    Session(String),
    Branches,
    BranchPrompt(ui::branches::Prompt),
    WorkingFiles(String),
    NewBranch,
    GitRevision(String),
    BranchActions(String),
    Messages,
    GitFilter(&'static str),
    Conflict(PathBuf),
}
#[derive(Clone, PartialEq)]
enum CommandId {
    Preferences,
    CycleFocus(bool),
    Maximize,
    Find,
    Data(D),
    Git(G),
    Pick(Picker),
    Open(PathBuf, Option<Position>),
    Usage(PathBuf, Position),
    Project,
    New(Agent),
    Session(String),
    Pin(String),
    Archive(String),
    Stop(String),
    Panel(Panel),
    Db,
    Connect,
    CreateDatabase,
    ForgetDatabase(PathBuf),
    Database(PathBuf),
    Table(String),
    Query,
    Writes,
    Shell,
    NewShell,
    SelectShell(usize),
    CloseShell(usize),
    Toggle(PathBuf),
    Collapse,
    Reveal,
    Review,
    Close,
    Back,
    Forward,
    Save,
    Reload(PathBuf),
    CopyDraft(PathBuf),
    Attach,
    Split,
    Filter,
    Refresh,
    Documentation,
    Definition,
    FindUsages,
    Quit,
}
struct Buffer {
    input: Field,
    doc: Option<Rc<language::Document>>,
    original: String,
    stamp: Option<SystemTime>,
    dirty: bool,
    _sub: Subscription,
}
struct Chat {
    info: Session,
    terminal: Option<Entity<Terminal>>,
    pending: bool,
}
struct Ide {
    root: PathBuf,
    settings: Settings,
    options: preferences::Options,
    dialog: Option<ui::dialogs::Dialog>,
    branch: String,
    branches: ui::branches::BranchMenu,
    focus: FocusHandle,
    panel: Panel,
    tree_focus: FocusHandle,
    toolbar_focus: FocusHandle,
    sidebar_focus: FocusHandle,
    workspace_focus: FocusHandle,
    data_focus: FocusHandle,
    tree_scroll: ScrollHandle,
    tree_index: usize,
    usages: Vec<(PathBuf, Position)>,
    dirs: HashSet<PathBuf>,
    tree: Vec<TreeEntry>,
    tree_motion: Option<ui::FolderMotion>,
    files: Arc<Vec<PathBuf>>,
    page: Page,
    history: Vec<(Page, Position)>,
    forward: Vec<(Page, Position)>,
    buffers: HashMap<PathBuf, Buffer>,
    server: Option<Arc<language::Server>>,
    events: mpsc::Receiver<language::Event>,
    sender: mpsc::Sender<language::Event>,
    status_since: Option<(String, Instant)>,
    chats: Vec<Chat>,
    last_agent: Option<String>,
    show_archived: bool,
    split: bool,
    shells: Vec<Entity<Terminal>>,
    shell: usize,
    show_shell: bool,
    exits: ui::layout::Exits,
    zoom: Option<ui::layout::Area>,
    last_area: ui::layout::Area,
    shell_focus: FocusHandle,
    split_focus: FocusHandle,
    drag: Option<ui::layout::Drag>,
    docs: ui::docs::Documentation,
    editor_origin: Point<Pixels>,
    show_db: bool,
    data: connections::Data,
    db: Option<PathBuf>,
    tables: Vec<String>,
    writes: bool,
    sql: Field,
    grid: database::Grid,
    query_id: u64,
    vcs: vcs::Vcs,
    picker: Option<Picker>,
    picker_anchor: Option<Point<Pixels>>,
    filter: Field,
    selected: usize,
    results_scroll: ScrollHandle,
    hits: Vec<(PathBuf, usize, String)>,
    search_id: u64,
    status: String,
    last_shift: Option<Instant>,
    command_held: bool,
    shift: bool,
    load_id: u64,
    ready: bool,
}
fn editor(lang: &'static str, text: String, w: &mut Window, cx: &mut App) -> Field {
    cx.new(|cx| {
        InputState::new(w, cx)
            .code_editor(lang)
            .line_number(true)
            .soft_wrap(false)
            .default_value(text)
    })
}
fn stamp(p: &Path) -> Option<SystemTime> {
    p.metadata().ok()?.modified().ok()
}
impl Ide {
    fn new(root: PathBuf, w: &mut Window, cx: &mut Cx) -> Self {
        let filter = cx.new(|cx| InputState::new(w, cx));
        cx.subscribe_in(&filter, w, |v, _, ev: &InputEvent, _, cx| {
            if matches!(ev, InputEvent::Change) {
                v.selected = 0;
                v.branches.reset();
                v.results_scroll.scroll_to_item(0);
                if v.picker == Some(Picker::Text) {
                    v.search(cx)
                }
                cx.notify()
            }
        })
        .detach();
        let focus = cx.focus_handle();
        w.focus(&focus);
        let (sender, events) = mpsc::channel();
        let mut v = Self {
            root: root.clone(),
            settings: Settings::default(),
            options: preferences::Options::new(w, cx),
            dialog: None,
            branch: String::new(),
            branches: Default::default(),
            focus,
            panel: Panel::Files,
            tree_focus: cx.focus_handle(),
            toolbar_focus: cx.focus_handle(),
            sidebar_focus: cx.focus_handle(),
            workspace_focus: cx.focus_handle(),
            data_focus: cx.focus_handle(),
            tree_scroll: ScrollHandle::new(),
            tree_index: 0,
            usages: vec![],
            dirs: Default::default(),
            tree: vec![],
            tree_motion: None,
            files: Default::default(),
            page: Page::Empty,
            history: vec![],
            forward: vec![],
            buffers: Default::default(),
            server: None,
            events,
            sender,
            status_since: None,
            chats: vec![],
            last_agent: None,
            show_archived: false,
            split: false,
            shells: vec![],
            shell: 0,
            show_shell: false,
            exits: Default::default(),
            zoom: None,
            last_area: ui::layout::Area::Workspace,
            shell_focus: cx.focus_handle(),
            split_focus: cx.focus_handle(),
            drag: None,
            docs: Default::default(),
            editor_origin: Default::default(),
            show_db: false,
            data: Default::default(),
            db: None,
            tables: vec![],
            writes: false,
            sql: editor("sql", "SELECT sqlite_version();".into(), w, cx),
            grid: Default::default(),
            query_id: 0,
            vcs: vcs::Vcs::new(w, cx),
            picker: None,
            picker_anchor: None,
            filter,
            selected: 0,
            results_scroll: ScrollHandle::new(),
            hits: vec![],
            search_id: 0,
            status: String::new(),
            last_shift: None,
            command_held: false,
            shift: false,
            load_id: 0,
            ready: false,
        };
        // The Root and Input keymaps dispatch before Div key-down listeners.
        // Route Relay bindings and modal Tab first, even between focus changes.
        let weak = cx.weak_entity();
        let window = w.window_handle();
        cx.intercept_keystrokes(move |event, w, cx| {
            if w.window_handle() == window {
                let _ = weak.update(cx, |v, cx| v.keys(&event.keystroke, w, cx));
            }
        })
        .detach();
        v.load(root, w, cx);
        let weak = cx.weak_entity();
        w.on_window_should_close(cx, move |w, cx| {
            weak.update(cx, |v, cx| v.save_all(w, cx)).unwrap_or(true)
        });
        cx.spawn_in(w, async move |weak, cx| {
            let mut tick = 0;
            loop {
                Timer::after(Duration::from_millis(200)).await;
                tick = (tick + 1) % 25;
                if weak
                    .update_in(cx, |v, w, cx| {
                        v.diagnostics(cx);
                        if let Some((message, started)) = &v.status_since
                            && message == &v.status
                            && started.elapsed() > Duration::from_secs(6)
                            && v.ready
                            && !v.vcs.busy
                            && v.picker.is_none()
                        {
                            v.status.clear();
                            cx.notify();
                        }
                        if tick % 5 == 0 {
                            v.reload_clean(w, cx)
                        }
                        if tick == 0 && v.ready && w.is_window_active() {
                            v.tree = project::tree(&v.root, &v.dirs);
                            if (v.panel == Panel::Commit || v.vcs.visible) && !v.vcs.busy {
                                v.git_refresh(false, cx)
                            }
                            if v.panel == Panel::Agents || v.chats.iter().any(|c| c.pending) {
                                v.scan_chats(cx)
                            }
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        v
    }
    fn load(&mut self, root: PathBuf, w: &mut Window, cx: &mut Cx) {
        self.dialog = None;
        self.exits = Default::default();
        self.zoom = None;
        self.last_area = ui::layout::Area::Workspace;
        self.docs.dismiss(cx);
        self.load_id += 1;
        self.root = root;
        w.set_window_title(&format!("{} — Relay", name(&self.root)));
        self.tree_index = 0;
        self.usages.clear();
        self.search_id += 1;
        self.settings = Settings::load(&self.root);
        self.panel = Panel::Files;
        self.branch.clear();
        self.branches = Default::default();
        self.picker = None;
        self.show_db = false;
        self.data = Default::default();
        self.split = false;
        self.last_agent = None;
        self.show_archived = false;
        self.page = Page::Empty;
        self.history.clear();
        self.forward.clear();
        self.buffers.clear();
        self.server = None;
        self.status_since = None;
        (self.sender, self.events) = mpsc::channel();
        self.shells.clear();
        self.chats.clear();
        self.db = None;
        self.tables.clear();
        self.writes = false;
        self.grid = Default::default();
        self.query_id += 1;
        self.sql = editor("sql", "SELECT sqlite_version();".into(), w, cx);
        self.vcs = vcs::Vcs::new(w, cx);
        self.dirs = HashSet::from([self.root.clone(), self.root.join("src")]);
        self.files = Default::default();
        self.tree.clear();
        self.tree_motion = None;
        self.show_shell = false;
        self.ready = false;
        self.status = format!("Opening {}…", name(&self.root));
        w.focus(&self.focus);
        // Finder launches may wait for consent to read Documents. Keep the
        // window and folder picker responsive while macOS handles that request.
        let root = self.root.clone();
        let id = self.load_id;
        let probe = cx
            .background_executor()
            .spawn(async move { fs::read_dir(root).map(drop) });
        cx.spawn_in(w, async move |weak, cx| {
            let result = probe.await;
            let _ = weak.update_in(cx, |v, w, cx| {
                if v.load_id != id {
                    return;
                }
                match result {
                    Ok(()) => v.start_project(w, cx),
                    Err(e) => v.status = format!("Could not open {} · {e}", name(&v.root)),
                }
                cx.notify()
            });
        })
        .detach()
    }
    fn start_project(&mut self, w: &mut Window, cx: &mut Cx) {
        self.ready = true;
        if cx.global::<Preferences>().open_shell {
            self.new_shell(false, w, cx);
        }
        self.status.clear();
        self.refresh(cx);

        w.focus(&self.workspace_focus);
        let path = self.settings.recent.iter().find(|p| p.is_file()).cloned();
        if let Some(path) = path {
            self.open(path, None, w, cx)
        } else {
            self.panel = Panel::Agents;
        }
        self.persist();
    }
    fn persist(&mut self) {
        if !self.ready {
            return;
        }
        if let Err(e) = self.settings.save(&self.root) {
            self.status = e.to_string()
        }
    }
    fn refresh(&mut self, cx: &mut Cx) {
        self.tree = project::tree(&self.root, &self.dirs);
        self.scan_chats(cx);
        let id = self.load_id;
        let root = self.root.clone();
        let task = cx
            .background_executor()
            .spawn(async move { (git::current_branch(&root), project::index(&root)) });
        cx.spawn(async move |weak, cx| {
            let (branch, files) = task.await;
            let _ = weak.update(cx, |v, cx| {
                if v.load_id == id {
                    v.branch = branch;
                    v.files = Arc::new(files);
                    cx.notify()
                }
            });
        })
        .detach()
    }
    fn diagnostics(&mut self, cx: &mut Cx) {
        while let Ok(event) = self.events.try_recv() {
            match event {
                language::Event::Ready => {}
                language::Event::Error(s) => self.status = s,
                language::Event::Diagnostics(d) => {
                    if let Some(path) = language::file(d.uri.as_str())
                        && let Some(b) = self.buffers.get(&path)
                    {
                        b.input.update(cx, |state, cx| {
                            let text = state.text().clone();
                            if let Some(set) = state.diagnostics_mut() {
                                set.reset(&text);
                                for mut error in d.diagnostics {
                                    for pos in [&mut error.range.start, &mut error.range.end] {
                                        *pos = to_editor(&text, *pos)
                                    }
                                    set.push(error)
                                }
                            }
                            cx.notify()
                        });
                    }
                }
            }
            cx.notify()
        }
    }
    fn buffer(&mut self, path: &Path, w: &mut Window, cx: &mut Cx) -> anyhow::Result<()> {
        if self.buffers.contains_key(path) {
            return Ok(());
        }
        let original = project::read(path)?;
        let (lang, language_id) = language::language(path);
        let input = editor(lang, original.clone(), w, cx);
        let mut doc = None;
        if let Some(id) = language_id {
            if self.server.is_none() {
                match language::Server::spawn(&self.root, self.sender.clone()) {
                    Ok(server) => {
                        self.server = Some(server);
                    }
                    Err(e) => self.status = format!("TypeScript unavailable · {e}"),
                }
            }
            if let Some(server) = &self.server {
                let link = Rc::new(language::Document::new(
                    server.clone(),
                    path,
                    id,
                    original.clone(),
                ));
                let provider = self
                    .docs
                    .provider(link.clone(), path.to_owned(), cx.weak_entity());
                input.update(cx, |s, _| {
                    s.lsp.hover_provider = Some(provider);
                    s.lsp.definition_provider = Some(link.clone());
                    s.lsp.completion_provider = Some(link.clone());
                });
                doc = Some(link)
            }
        }
        let p = path.to_owned();
        let sub = cx.subscribe(&input, move |v, input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change)
                && let Some(b) = v.buffers.get_mut(&p)
            {
                let value = input.read(cx).value().to_string();
                b.dirty = value != b.original;
                if let Some(doc) = &b.doc {
                    doc.update(value)
                }
                cx.notify()
            }
        });
        self.buffers.insert(
            path.to_owned(),
            Buffer {
                input,
                doc,
                original,
                stamp: stamp(path),
                dirty: false,
                _sub: sub,
            },
        );
        Ok(())
    }
    fn location(&self, cx: &App) -> (Page, Position) {
        let pos = if let Page::File(p) = &self.page {
            self.buffers[p].input.read(cx).cursor_position()
        } else {
            Position::default()
        };
        (self.page.clone(), pos)
    }
    fn visit(&mut self, page: Page, cx: &App) {
        if self.page != page {
            self.history.push(self.location(cx));
            self.forward.clear()
        }
        self.page = page;
    }
    fn open(&mut self, path: PathBuf, pos: Option<Position>, w: &mut Window, cx: &mut Cx) {
        if matches!(
            path.extension().and_then(|s| s.to_str()),
            Some("db" | "sqlite" | "sqlite3")
        ) {
            self.connect(path, cx);
            return;
        }
        if let Err(e) = self.buffer(&path, w, cx) {
            self.status = e.to_string();
            return;
        }
        if pos.is_some() && self.page == Page::File(path.clone()) {
            self.history.push(self.location(cx));
            self.forward.clear()
        }
        self.visit(Page::File(path.clone()), cx);
        self.settings.recent.retain(|p| p != &path);
        self.settings.recent.insert(0, path.clone());
        self.settings.recent.truncate(80);
        self.persist();
        self.reveal(false);
        self.focus_page(w, cx);
        if let Some(pos) = pos {
            self.jump(pos, w, cx)
        }
    }
    fn reveal(&mut self, force: bool) {
        self.tree_motion = None;
        if let Page::File(path) = &self.page {
            if !force && !project::auto_reveal(&self.root, path) {
                return;
            }
            for p in path
                .ancestors()
                .skip(1)
                .take_while(|p| p.starts_with(&self.root))
            {
                self.dirs.insert(p.to_owned());
            }
            self.tree = project::tree(&self.root, &self.dirs);
            if let Some(i) = self.tree.iter().position(|(p, _, _)| p == path) {
                self.tree_index = i;
                self.tree_scroll.scroll_to_item(i);
            }
        }
    }
    fn jump(&self, pos: Position, w: &mut Window, _cx: &mut Cx) {
        if let Page::File(p) = &self.page {
            let input = self.buffers[p].input.clone();
            // The input can only scroll to a remote line after its initial layout.
            w.on_next_frame(move |w, cx| {
                if !input.focus_handle(cx).is_focused(w) {
                    return;
                }
                input.update(cx, |state, cx| {
                    let mut pos = pos;
                    pos.line = pos
                        .line
                        .min(state.text().lines_len().saturating_sub(1) as u32);
                    state.set_cursor_position(pos, w, cx);
                    cx.notify()
                });
            });
        }
    }
    fn page_handle(&self, cx: &App) -> FocusHandle {
        match &self.page {
            Page::File(p) => self.buffers[p].input.focus_handle(cx),
            Page::DataSource if self.bucket().is_some() => self.workspace_focus.clone(),
            Page::DataSource => self.sql.focus_handle(cx),
            Page::Review => self.workspace_focus.clone(),
            Page::Agent(id) => self
                .terminal(id)
                .map(|t| t.read(cx).focus.clone())
                .unwrap_or(self.workspace_focus.clone()),
            Page::Empty => self.workspace_focus.clone(),
        }
    }
    fn focus_page(&self, w: &mut Window, cx: &App) {
        self.focus_area(self.zoom.unwrap_or(ui::layout::Area::Workspace), w, cx)
    }
    fn navigate(&mut self, back: bool, w: &mut Window, cx: &mut Cx) {
        let stack = if back {
            &mut self.history
        } else {
            &mut self.forward
        };
        if let Some((page, pos)) = stack.pop() {
            let loc = self.location(cx);
            if back {
                self.forward.push(loc)
            } else {
                self.history.push(loc)
            }
            self.page = page;
            self.reveal(false);
            self.focus_page(w, cx);
            self.jump(pos, w, cx);
            if let Page::Agent(id) = &self.page {
                self.last_agent = Some(id.clone())
            }
        }
    }
    fn usages(&mut self, w: &mut Window, cx: &mut Cx) {
        let Page::File(path) = &self.page else { return };
        let b = &self.buffers[path];
        let Some(doc) = &b.doc else {
            self.status = "Find Usages requires a JavaScript or TypeScript file".into();
            return;
        };
        let input = b.input.read(cx);
        let task = doc.usages(input.text(), input.cursor());
        let source = self.page.clone();
        self.usages.clear();
        self.pick(Picker::Usages, w, cx);
        self.status = "Searching…".into();
        cx.spawn_in(w, async move |weak, cx| {
            let result = task.await;
            let _ = weak.update_in(cx, |v, _, cx| {
                if v.page != source || v.picker != Some(Picker::Usages) {
                    return;
                }
                v.status = match result {
                    Ok(locations) => {
                        v.usages = locations;
                        format!("{} locations", v.usages.len())
                    }
                    Err(e) => e.to_string(),
                };
                cx.notify()
            });
        })
        .detach()
    }
    fn definition(&mut self, w: &mut Window, cx: &mut Cx) {
        let Page::File(path) = &self.page else { return };
        let b = &self.buffers[path];
        let Some(doc) = &b.doc else { return };
        let input = b.input.read(cx);
        let task = doc.definition(input.text(), input.cursor());
        let source = self.page.clone();
        cx.spawn_in(w, async move |weak, cx| {
            let result = task.await;
            let _ = weak.update_in(cx, |v, w, cx| {
                if v.page != source {
                    return;
                }
                match result {
                    Ok((path, pos)) => {
                        if let Err(e) = v.buffer(&path, w, cx) {
                            v.status = e.to_string()
                        } else {
                            let pos = to_editor(v.buffers[&path].input.read(cx).text(), pos);
                            v.open(path, Some(pos), w, cx)
                        }
                    }
                    Err(e) => v.status = e.to_string(),
                }
                cx.notify()
            });
        })
        .detach();
    }
    fn reload_clean(&mut self, w: &mut Window, cx: &mut Cx) {
        for (path, b) in self.buffers.iter_mut() {
            let new = stamp(path);
            if b.stamp == new || b.dirty || new.is_none() {
                continue;
            }
            if let Ok(value) = project::read(path) {
                b.stamp = new;
                if b.original == value {
                    continue;
                }
                let focus = w.focused(cx);
                b.original = value.clone();
                b.input.update(cx, |s, cx| {
                    let mut pos = s.cursor_position();
                    s.set_value(value, w, cx);
                    pos.line = pos.line.min(s.text().lines_len().saturating_sub(1) as u32);
                    s.set_cursor_position(pos, w, cx)
                });
                if let Some(handle) = focus {
                    w.focus(&handle)
                }
            }
        }
    }
    fn save_all(&mut self, w: &mut Window, cx: &mut Cx) -> bool {
        for (path, b) in self.buffers.iter_mut() {
            if !b.dirty {
                continue;
            }
            let value = b.input.read(cx).value().to_string();
            if let Err(e) = project::save(path, &b.original, &value) {
                self.status = e.to_string();
                let path = path.clone();
                self.pick(Picker::Conflict(path), w, cx);
                return false;
            }
            b.original = value;
            b.stamp = stamp(path);
            b.dirty = false;
            if let Some(doc) = &b.doc {
                doc.saved()
            }
        }
        self.persist();
        cx.notify();
        true
    }
    fn new_shell(&mut self, focus: bool, w: &mut Window, cx: &mut Cx) {
        let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".into());
        match Terminal::spawn(&self.root, &shell, &["-l".into()], cx) {
            Ok(term) => {
                self.shell = self.shells.len();
                self.vcs.visible = false;
                self.show_shell = true;
                if focus {
                    w.focus(&term.read(cx).focus)
                }
                self.shells.push(term)
            }
            Err(e) => self.status = e.to_string(),
        }
    }
    fn scan_chats(&mut self, cx: &mut Cx) {
        let root = self.root.clone();
        let id = self.load_id;
        let task = cx
            .background_executor()
            .spawn(async move { project::sessions(&root) });
        cx.spawn(async move |weak, cx| {
            let list = task.await;
            let _ = weak.update(cx, |v, cx| {
                if id != v.load_id {
                    return;
                }
                for entry in list {
                    if let Some(chat) = v.chats.iter_mut().find(|c| c.info.id == entry.id) {
                        chat.info = entry;
                        chat.pending = false;
                    } else if entry.agent == Agent::Codex
                        && let Some(chat) = v
                            .chats
                            .iter_mut()
                            .filter(|c| {
                                c.pending
                                    && c.terminal.is_some()
                                    && entry.created.saturating_sub(c.info.created) < 86400
                                    && c.info.agent == Agent::Codex
                                    && c.info.created <= entry.created
                            })
                            .max_by_key(|c| c.info.created)
                    {
                        let old = chat.info.id.clone();
                        let new = entry.id.clone();
                        if let Some(title) = v.settings.names.remove(&old) {
                            v.settings.names.insert(new.clone(), title);
                        }
                        if v.settings.pins.remove(&old) {
                            v.settings.pins.insert(new.clone());
                        }
                        if v.settings.archived.remove(&old) {
                            v.settings.archived.insert(new.clone());
                        }
                        if v.last_agent.as_ref() == Some(&old) {
                            v.last_agent = Some(new.clone())
                        }
                        for page in std::iter::once(&mut v.page).chain(
                            v.history
                                .iter_mut()
                                .chain(v.forward.iter_mut())
                                .map(|x| &mut x.0),
                        ) {
                            if *page == Page::Agent(old.clone()) {
                                *page = Page::Agent(new.clone())
                            }
                        }
                        chat.info = entry;
                        chat.pending = false;
                        v.persist()
                    } else {
                        v.chats.push(Chat {
                            info: entry,
                            terminal: None,
                            pending: false,
                        })
                    }
                }
                v.sort_chats();
                cx.notify()
            });
        })
        .detach();
    }
    fn sort_chats(&mut self) {
        self.chats.sort_by_key(|c| {
            (
                !self.settings.pins.contains(&c.info.id),
                std::cmp::Reverse(c.info.time),
            )
        })
    }
    fn title(&self, id: &str) -> String {
        self.settings
            .names
            .get(id)
            .cloned()
            .or_else(|| {
                self.chats
                    .iter()
                    .find(|c| c.info.id == id)
                    .map(|c| c.info.title.clone())
            })
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "New Session".into())
    }
    fn split_visible(&self) -> bool {
        self.split && self.last_agent.is_some() && matches!(self.page, Page::File(_) | Page::Review)
    }
    fn terminal(&self, id: &str) -> Option<&Entity<Terminal>> {
        self.chats
            .iter()
            .find(|c| c.info.id == id)?
            .terminal
            .as_ref()
    }
    fn session(&mut self, id: String, w: &mut Window, cx: &mut Cx) {
        let Some(chat) = self.chats.iter_mut().find(|c| c.info.id == id) else {
            return;
        };
        if chat.terminal.as_ref().is_none_or(|t| t.read(cx).ended()) {
            let (program, args) = chat.info.agent.command(&id, !chat.pending);
            if chat.pending {
                chat.info.created = project::now();
            }
            match Terminal::spawn(&self.root, &program, &args, cx) {
                Ok(term) => chat.terminal = Some(term),
                Err(e) => {
                    self.status = format!("{} · {e}", chat.info.agent.label());
                    return;
                }
            }
        }
        self.settings.agent = chat.info.agent;
        self.last_agent = Some(id.clone());
        if !(self.split_visible() && self.page == Page::Review) {
            self.panel = Panel::Agents;
        }
        if self.split_visible() {
            w.focus(&self.terminal(&id).unwrap().read(cx).focus)
        } else {
            self.visit(Page::Agent(id), cx);
            self.focus_page(w, cx)
        }
        self.persist()
    }
    fn connect(&mut self, path: PathBuf, cx: &mut Cx) {
        match database::tables(&path) {
            Ok(tables) => {
                self.data.id += 1;
                self.data.active = None;
                self.data.feedback.clear();
                self.tables = tables;
                self.show_db = true;
                self.writes = false;
                if !self.settings.databases.contains(&path) {
                    self.settings.databases.push(path.clone());
                    self.persist()
                }
                self.query_id += 1;
                self.db = Some(path);
                self.grid = Default::default();
                self.visit(Page::DataSource, cx)
            }
            Err(e) => self.status = e.to_string(),
        }
    }
    fn query(&mut self, cx: &mut Cx) {
        let path = self.db.clone();
        let source = self.source().cloned();
        if self.bucket().is_some() || (path.is_none() && source.is_none()) {
            return;
        }
        let sql = self.sql.read(cx).value();
        let write = self.writes;
        self.query_id += 1;
        let id = self.query_id;
        self.grid = database::Grid {
            message: "Running…".into(),
            ..Default::default()
        };
        let task = cx.background_executor().spawn(async move {
            if let Some(s) = source {
                (s.sql(&sql, write), Ok(vec![]))
            } else {
                let path = path.unwrap();
                (database::query(&path, &sql, write), database::tables(&path))
            }
        });
        cx.spawn(async move |weak, cx| {
            let (result, tables) = task.await;
            let _ = weak.update(cx, |v, cx| {
                if id != v.query_id {
                    return;
                }
                if let Ok(t) = tables {
                    v.tables = t
                }
                v.grid = result.unwrap_or_else(|e| database::Grid {
                    message: e.to_string(),
                    ..Default::default()
                });
                cx.notify()
            });
        })
        .detach()
    }
}
fn to_editor(text: &gpui_component::input::Rope, mut p: Position) -> Position {
    p.line = p.line.min(text.lines_len().saturating_sub(1) as u32);
    let mut n = 0;
    p.character = text
        .slice_line(p.line as usize)
        .chars()
        .take_while(|c| {
            n += c.len_utf16() as u32;
            n <= p.character
        })
        .count() as u32;
    p
}
fn main() {
    let mut paths =
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).collect::<Vec<_>>();
    paths.extend([
        project::home().join(".local/bin"),
        "/opt/homebrew/bin".into(),
        "/usr/local/bin".into(),
        project::home().join(".bun/bin"),
    ]);
    // Initialize the environment before GPUI creates any worker threads.
    unsafe { std::env::set_var("PATH", std::env::join_paths(paths).unwrap()) }
    let root = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
        .or_else(|| {
            fs::read_to_string(project::config().join("last"))
                .ok()
                .map(PathBuf::from)
                .filter(|p| p.is_dir())
        })
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")))
        .canonicalize()
        .unwrap_or_else(|_| project::home());
    Application::new().with_assets(ui::Assets).run(move |cx| {
        gpui_component::init(cx);
        #[cfg(target_os = "macos")]
        unsafe {
            relay_install_reopen()
        };
        language::register_syntax();
        cx.set_global(Preferences::load());
        cx.global::<Preferences>().clone().apply(cx);
        menu::install(cx);
        // AppKit can reenter GPUI's key-window handler during saved-window
        // restoration. Activate first and open our single window on a later tick.
        cx.activate(true);
        cx.spawn(async move |cx| {
            Timer::after(Duration::from_millis(200)).await;
            let _ = cx.update(move |cx| {
                let screen = cx.primary_display().unwrap().bounds().size;
                let size = size(
                    screen.width.min(px(1280.)),
                    (screen.height - px(65.)).min(px(1329.)),
                );
                cx.open_window(
                    WindowOptions {
                        titlebar: Some(TitlebarOptions {
                            title: Some("Relay".into()),
                            appears_transparent: true,
                            traffic_light_position: Some(point(px(14.), px(15.))),
                        }),
                        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                            None, size, cx,
                        ))),
                        window_min_size: Some(gpui::size(px(800.), px(540.))),
                        ..Default::default()
                    },
                    move |w, cx| {
                        let ide = cx.new(|cx| Ide::new(root, w, cx));
                        cx.new(|cx| Root::new(ide, w, cx))
                    },
                )
                .unwrap();
                cx.on_window_closed(|cx| cx.quit()).detach();
            });
        })
        .detach();
    })
}

#[cfg(target_os = "macos")]
unsafe extern "C" {
    fn relay_install_reopen();
    fn relay_refresh_pointer(command: bool);
    #[cfg(test)]
    fn relay_test_reopen() -> i32;
}
#[cfg(all(test, target_os = "macos"))]
#[::core::prelude::v1::test]
fn dock_raises_background_window() {
    unsafe {
        relay_install_reopen();
        assert_eq!(
            relay_test_reopen(),
            1,
            "Dock reopen must activate Relay and raise its visible window"
        );
    }
}
