use super::*;

mod database;
mod dispatch;
mod focus;
mod keyboard;
pub mod menu;
mod registry;
mod session;
mod shell;
mod shortcuts;
pub use database::DatabaseAction;
pub use registry::{SHORTCUTS, Shortcut, searchable};
pub use session::SessionAction;
pub use shell::ShellAction;
pub use shortcuts::{chord, display, hint};

/// Typed handlers own the behavior of each command family. UI entry points
/// go through Ide::act to handle transient views and notify the window once.
pub trait IdeAction {
    fn perform(self, ide: &mut Ide, w: &mut Window, cx: &mut Cx);
}

#[derive(Clone, PartialEq)]
pub enum IdeCommand {
    Preferences,
    CycleFocus(bool),
    Maximize,
    Find,
    Data(SourceAction),
    Git(GitAction),
    Pick(Picker),
    Open(PathBuf, Option<Position>),
    Usage(PathBuf, Position),
    Project,

    Sessions(SessionAction),
    Terminal(ShellAction),
    Sql(DatabaseAction),
    Panel(Panel),
    Db,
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
    Refresh,
    Documentation,
    Definition,
    FindUsages,
    Quit,
}
