use super::*;
use gpui_component::input;

#[derive(gpui::Action, Clone, PartialEq, Eq, serde::Deserialize)]
#[action(namespace=relay,no_json)]
pub struct Run(pub String);

pub fn install(cx: &mut App) {
    let item = |title: &'static str| MenuItem::action(title, Run(title.into()));
    let menu = |title: &'static str, items| Menu {
        name: title.into(),
        items,
    };
    cx.set_menus(vec![
        menu(
            "Relay",
            vec![
                item("Settings…"),
                item("Find Action…"),
                MenuItem::separator(),
                item("Quit Relay"),
            ],
        ),
        menu(
            "File",
            vec![
                item("New File…"),
                item("Open Project…"),
                item("Recent Files"),
                MenuItem::separator(),
                item("Save All"),
                item("Close Editor"),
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
                item("Find in Files…"),
            ],
        ),
        menu(
            "View",
            vec![
                item("Project"),
                item("Agent Sessions"),
                item("Database"),
                item("Terminal"),
                item("Split Editor and Session"),
                item("Maximize or Restore Pane"),
            ],
        ),
        menu(
            "Navigate",
            vec![
                item("Back"),
                item("Forward"),
                MenuItem::separator(),
                item("Go to File…"),
                item("Go to Line…"),
                item("Go to Definition"),
                item("Find Usages"),
                item("Select Opened File"),
            ],
        ),
        menu(
            "Sessions",
            vec![
                item("New Codex Session"),
                item("New Claude Session"),
                item("Search Sessions…"),
                item("Attach Current File"),
                item("Review Code"),
            ],
        ),
        menu(
            "Git",
            vec![
                item("Commit…"),
                item("Review Code"),
                item("Git Log"),
                item("Branches…"),
                MenuItem::separator(),
                item("Show History"),
                item("Git for Selection"),
                item("Push…"),
                item("Pull…"),
                item("Fetch"),
            ],
        ),
        menu(
            "Tools",
            vec![
                item("New Terminal"),
                item("Connect SQLite…"),
                item("Create SQLite Database…"),
                item("Refresh Project"),
            ],
        ),
    ])
}
impl Ide {
    pub fn menu(&mut self, run: &Run, w: &mut Window, cx: &mut Cx) {
        use CommandId::*;
        let a = match run.0.as_str() {
            "Settings…" => Preferences,
            "Find Action…" => Pick(Picker::Actions),
            "Quit Relay" => Quit,
            "New File…" => Pick(Picker::NewFile),
            "Open Project…" => Project,
            "Recent Files" => Pick(Picker::Recent),
            "Save All" => Save,
            "Close Editor" => Close,
            "Find in Files…" => Pick(Picker::Text),
            "Project" => Panel(crate::Panel::Files),
            "Agent Sessions" => Panel(crate::Panel::Agents),
            "Database" => Db,
            "Terminal" => Shell,
            "Split Editor and Session" => Split,
            "Maximize or Restore Pane" => Maximize,
            "Back" => Back,
            "Forward" => Forward,
            "Go to File…" => Pick(Picker::Files),
            "Go to Line…" => Pick(Picker::Line),
            "Go to Definition" => Definition,
            "Find Usages" => FindUsages,
            "Select Opened File" => Reveal,
            "New Codex Session" => New(Agent::Codex),
            "New Claude Session" => New(Agent::Claude),
            "Search Sessions…" => Pick(Picker::Sessions),
            "Attach Current File" => Attach,
            "Review Code" => Review,
            "Commit…" => Panel(crate::Panel::Commit),
            "Git Log" => Git(G::Toggle),
            "Branches…" => Pick(Picker::Branches),
            "Git for Selection" => Git(G::Menu(None)),
            "Show History" => Git(G::History(false)),
            "Push…" => Git(G::Run(git::Operation::Push)),
            "Pull…" => Git(G::Run(git::Operation::Pull)),
            "Fetch" => Git(G::Execute(git::Operation::Fetch)),
            "New Terminal" => NewShell,
            "Connect SQLite…" => Connect,
            "Create SQLite Database…" => CreateDatabase,
            "Refresh Project" => Refresh,
            _ => return,
        };
        if self.dialog.is_some() {
            if a == Close {
                self.close_dialog(false, w, cx)
            }
        } else if self.options.open && a == Close {
            self.options_close(false, w, cx)
        } else if (!self.options.open && self.data.form.is_none()) || a == Quit {
            self.act(a, w, cx)
        }
    }
}
