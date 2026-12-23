use super::registry::ActionId;
use super::{Cx, EditorAction, GitAction, Ide, IdeCommand};
use gpui::{App, Menu, MenuItem, Window};
use gpui_component::input;

#[derive(gpui::Action, Clone, PartialEq, Eq, serde::Deserialize)]
#[action(namespace=relay,no_json)]
pub struct Run(pub ActionId);

pub fn install(cx: &mut App) {
    let item = |title: &'static str, id| MenuItem::action(title, Run(id));
    let menu = |title: &'static str, items| Menu {
        name: title.into(),
        items,
    };
    let mut sessions = if cx.global::<crate::app::Preferences>().only_agent.is_some() {
        vec![item("New Session", ActionId::NewSession)]
    } else {
        vec![
            item("New Codex Session", ActionId::Codex),
            item("New Claude Session", ActionId::Claude),
        ]
    };
    sessions.extend([
        item("Search Sessions…", ActionId::SearchSessions),
        item("Attach Current File", ActionId::Attach),
        item("Review Code", ActionId::Review),
    ]);
    cx.set_menus(vec![
        menu(
            "Relay",
            vec![
                item("Check for Updates…", ActionId::CheckUpdates),
                MenuItem::separator(),
                item("Settings…", ActionId::Preferences),
                item("Find Action…", ActionId::Actions),
                MenuItem::separator(),
                item("Quit Relay", ActionId::Quit),
            ],
        ),
        menu(
            "File",
            vec![
                item("New File…", ActionId::NewFile),
                item("Open Project…", ActionId::Project),
                item("Recent Files, Sessions, and Tables", ActionId::Recent),
                MenuItem::separator(),
                item("Save All", ActionId::Save),
                item("Close Editor", ActionId::Close),
            ],
        ),
        menu(
            "Edit",
            vec![
                MenuItem::action("Undo", input::Undo),
                MenuItem::action("Redo", input::Redo),
                MenuItem::separator(),
                MenuItem::action("Cut", input::Cut),
                MenuItem::action("Copy", input::Copy),
                MenuItem::action("Paste", input::Paste),
                MenuItem::action("Select All", input::SelectAll),
                MenuItem::separator(),
                MenuItem::action("Find…", input::Search),
                item("Find in Files…", ActionId::Search),
            ],
        ),
        menu(
            "View",
            vec![
                item("Project", ActionId::Files),
                item("Agent Sessions", ActionId::Sessions),
                item("Database", ActionId::Database),
                item("Terminal", ActionId::Terminal),
                item("Split Editor and Session", ActionId::Split),
                item("Maximize or Restore Pane", ActionId::Maximize),
            ],
        ),
        menu(
            "Navigate",
            vec![
                item("Back", ActionId::Back),
                item("Forward", ActionId::Forward),
                MenuItem::separator(),
                item("Go to File…", ActionId::Open),
                item("Go to Line…", ActionId::Line),
                item("Go to Definition", ActionId::Definition),
                item("Find Usages", ActionId::Usages),
                item("Select Opened File", ActionId::Reveal),
            ],
        ),
        menu(
            "Run",
            vec![
                item("Run Selected Configuration", ActionId::StartRun),
                item("Stop Selected Configuration", ActionId::StopRun),
                MenuItem::separator(),
                item("Choose Configuration…", ActionId::PickRun),
                item("New Configuration…", ActionId::NewRun),
                item("Edit Selected Configuration…", ActionId::EditRun),
            ],
        ),
        menu("Sessions", sessions),
        menu(
            "Git",
            vec![
                item("Commit…", ActionId::Commit),
                item("Pull Requests", ActionId::Pulls),
                item("Review Code", ActionId::Review),
                item("Git Log", ActionId::Log),
                item("Branches…", ActionId::Branches),
                MenuItem::separator(),
                item("Show History", ActionId::History),
                item("Git for Selection", ActionId::Menu),
                item("Push…", ActionId::Push),
                item("Pull…", ActionId::Pull),
                item("Fetch", ActionId::Fetch),
            ],
        ),
        menu(
            "Tools",
            vec![
                item("New Terminal", ActionId::NewTerminal),
                item("Connect SQLite…", ActionId::Connect),
                item("Create SQLite Database…", ActionId::Create),
                item("Refresh Project", ActionId::Refresh),
            ],
        ),
    ])
}
impl Ide {
    pub fn menu(&mut self, run: &Run, w: &mut Window, cx: &mut Cx) {
        use IdeCommand::*;
        let a = run.0.command();
        if a == CheckUpdates {
            self.act(a, w, cx)
        } else if self.dialog.is_some() {
            if a == Editor(EditorAction::Close) {
                self.close_dialog(false, w, cx)
            }
        } else if self.vcs.pulls.editor.is_some() && a != Quit {
            if a == Editor(EditorAction::Close) {
                self.act(
                    Git(GitAction::Pull(crate::app::vcs::pulls::Action::Done)),
                    w,
                    cx,
                );
            }
        } else if self.options.open && a == Editor(EditorAction::Close) {
            self.options_close(false, w, cx)
        } else if (!self.options.open && self.data.form.is_none()) || a == Quit {
            self.act(a, w, cx)
        }
    }
}
