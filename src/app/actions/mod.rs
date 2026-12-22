use super::{Cx, GitAction, Ide, Panel, Picker, RunAction, SourceAction};
use gpui::Window;

mod database;
mod dispatch;
mod editor;
mod explorer;
mod focus;
mod keyboard;
pub mod menu;
mod registry;
mod session;
mod shell;
mod shortcuts;
pub use database::DatabaseAction;
pub use editor::EditorAction;
pub use explorer::ExplorerAction;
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
    ToggleWrap,
    CheckUpdates,
    CycleFocus(bool),
    Maximize,
    Editor(EditorAction),
    Explorer(ExplorerAction),
    Data(SourceAction),
    Git(GitAction),
    Pick(Picker),
    Project,
    Sessions(SessionAction),
    Terminal(ShellAction),
    Sql(DatabaseAction),
    Panel(Panel),
    Run(RunAction),
    Review,
    Back,
    Forward,
    Refresh,
    Quit,
}
