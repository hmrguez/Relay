mod actions;
mod connections;
mod editor;
mod files;
mod lifecycle;
mod navigation;
mod picker;
mod preferences;
mod runs;
mod sessions;
mod shells;
mod startup;
mod ui;
mod vcs;
mod window;

use crate::{database, git, language, palette, project, sources, terminal, utils};
use actions::{
    DatabaseAction, EditorAction, ExplorerAction, IdeAction, IdeCommand, SessionAction, ShellAction,
};
use connections::{DataView, DatabaseTarget, SourceAction, Table};
use database::{Relation, RelationKind};
use editor::code_input;
use gpui::{prelude::*, *};
use gpui_component::{
    Theme,
    input::{InputEvent, InputState, Position, RopeExt},
};
use picker::Picker;
use preferences::Preferences;
use project::{Agent, PreviewKind, Session, Settings};
use runs::RunAction;
pub use startup::run;
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant, SystemTime},
};
use terminal::Terminal;
use utils::{name, stamp};
use vcs::GitAction;

type Cx<'a> = Context<'a, Ide>;
type TreeEntry = (PathBuf, usize, bool);
type Field = Entity<InputState>;
#[derive(Clone, Copy, PartialEq, Eq)]
enum Panel {
    Pulls,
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
struct Ide {
    root: PathBuf,
    settings: Settings,
    options: preferences::Options,
    dialog: Option<ui::dialogs::Dialog>,
    branch: String,
    focus: FocusHandle,
    panel: Panel,
    toolbar_focus: FocusHandle,
    sidebar_focus: FocusHandle,
    workspace_focus: FocusHandle,
    page: Page,
    history: Vec<(Page, Option<Position>)>,
    forward: Vec<(Page, Option<Position>)>,
    status_since: Option<(String, Instant)>,
    exits: ui::layout::Exits,
    zoom: Option<ui::layout::Area>,
    last_area: ui::layout::Area,
    split_focus: FocusHandle,
    drag: Option<ui::layout::Drag>,

    files: files::FileTree,
    editor: editor::Editor,
    sessions: sessions::Sessions,
    shells: shells::Shells,
    console: connections::Console,
    data: connections::Data,
    vcs: vcs::Vcs,
    picker: picker::PickerState,
    status: String,
    last_shift: Option<Instant>,
    command_held: bool,
    shift: bool,
    load_id: u64,
    ready: bool,
}
