use super::{
    DatabaseAction, EditorAction, ExplorerAction, GitAction, IdeCommand, Panel, Picker, RunAction,
    SessionAction, ShellAction,
};
use crate::{git, project::Agent};
use IdeCommand as A;
pub struct Shortcut {
    pub id: &'static str,
    pub name: &'static str,
    pub group: &'static str,
    pub action: A,
    pub default: &'static str,
}

impl Shortcut {
    pub fn can_share_with(&self, other: &str) -> bool {
        matches!(
            (self.id, other),
            ("new_file", "new_session")
                | ("new_session", "new_file")
                | ("query", "commit_message")
                | ("commit_message", "query")
        )
    }
}

// The string key is persisted. Keep it stable if the title or Rust name changes.
macro_rules! shortcuts {
    ($($group:literal => [$($variant:ident $id:literal => $name:literal,$action:expr,$key:literal;)*])*) => {
        #[derive(Clone, Copy, PartialEq, Eq, serde::Deserialize)]
        pub enum ActionId { $($($variant,)*)* }

        pub const SHORTCUTS: &[Shortcut] = &[$($(Shortcut {
            id: $id, name: $name, group: $group, action: $action, default: $key,
        },)*)*];

        impl ActionId {
            pub fn command(self) -> A {
                match self { $($(Self::$variant => $action,)*)* }
            }
        }
    }
}
shortcuts! {
    "Toolbar" => [
        Sessions "sessions" => "Agent sessions", A::Panel(Panel::Agents), "cmd-1";
        Files "files" => "Project tree", A::Panel(Panel::Files), "cmd-2";
        Commit "commit" => "Commit panel", A::Panel(Panel::Commit), "cmd-3";
        Review "review" => "Review changes", A::Review, "cmd-4";
        Split "split" => "Split editor and session", A::Sessions(SessionAction::Split), "cmd-5";
        Log "log" => "Git log", A::Git(GitAction::Toggle), "cmd-6";
        Terminal "terminal" => "Terminal", A::Terminal(ShellAction::Toggle), "cmd-7";
        Database "database" => "Database", A::Sql(DatabaseAction::Toggle), "cmd-8";
    ]
    "Run" => [
        StartRun "run" => "Run selected configuration", A::Run(RunAction::Start), "cmd-r";
        PickRun "pick_run" => "Choose run configuration", A::Pick(Picker::Runs), "alt-cmd-r";
        StopRun "stop_run" => "Stop selected configuration", A::Run(RunAction::Stop), "cmd-.";
        NewRun "new_run" => "New run configuration", A::Run(RunAction::New), "";
        EditRun "edit_run" => "Edit selected configuration", A::Run(RunAction::EditSelected), "";
    ]
    "Workspace" => [
        Actions "actions" => "Find action", A::Pick(Picker::Actions), "cmd-shift-a";
        CheckUpdates "check_updates" => "Check for Updates…", A::CheckUpdates, "";
        Preferences "preferences" => "Settings", A::Preferences, "cmd-,";
        Maximize "maximize" => "Maximize or restore focused pane", A::Maximize, "cmd-shift-m";
        Cycle "cycle" => "Focus next pane", A::CycleFocus(false), "f6";
        ReverseCycle "reverse_cycle" => "Focus previous pane", A::CycleFocus(true), "shift-f6";
        Project "project" => "Open project", A::Project, "cmd-o";
        TerminalAlt "terminal_alt" => "Terminal (alternate)", A::Terminal(ShellAction::Toggle), "alt-f12";
        Shell "shell" => "Terminal (backtick)", A::Terminal(ShellAction::Toggle), "cmd-`";
        NewTerminal "new_terminal" => "New terminal", A::Terminal(ShellAction::New), "";
        Refresh "refresh" => "Refresh project", A::Refresh, "";
        Quit "quit" => "Quit Relay", A::Quit, "cmd-q";
    ]
    "Prompting and review" => [
        NewSession "new_session" => "New session", A::Sessions(SessionAction::NewDefault), "cmd-n";
        Choose "choose" => "Choose agent for new session", A::Pick(Picker::Agents), "alt-shift-enter";
        Codex "codex" => "New Codex session", A::Sessions(SessionAction::New(Agent::Codex)), "";
        Claude "claude" => "New Claude session", A::Sessions(SessionAction::New(Agent::Claude)), "";
        NewSessionFolder "new_session_folder" => "New session folder", A::Pick(Picker::NewSessionFolder(None)), "";
        SearchSessions "search_sessions" => "Search sessions", A::Pick(Picker::Sessions), "";
        Attach "attach" => "Attach current file", A::Sessions(SessionAction::Attach), "";
        SplitAlt "split_alt" => "Split editor and session (alternate)", A::Sessions(SessionAction::Split), "cmd-\\";
        ReviewAlt "review_alt" => "Review changes (alternate)", A::Review, "cmd-shift-r";
        ReviewGroups "review_groups" => "Show review groups", A::Git(GitAction::Guided(crate::app::vcs::groups::Action::Show(true))), "";
        ReviewFiles "review_files" => "Show review files", A::Git(GitAction::Guided(crate::app::vcs::groups::Action::Show(false))), "";
        ReviewSearch "review_search" => "Find review edits", A::Git(GitAction::Guided(crate::app::vcs::groups::Action::Search)), "";
        ReviewExpandAll "review_expand_all" => "Expand all repeated edits", A::Git(GitAction::Guided(crate::app::vcs::groups::Action::ExpandAll)), "";
        ReviewPromote "review_promote" => "Toggle separate review of this edit", A::Git(GitAction::Guided(crate::app::vcs::groups::Action::Promote)), "";
        ReviewToggleSet "review_toggle_set" => "Expand or collapse matching edits", A::Git(GitAction::Guided(crate::app::vcs::groups::Action::ToggleSet)), "";
        ReviewCheck "review_check" => "Toggle edit check", A::Git(GitAction::Guided(crate::app::vcs::groups::Action::ToggleCheck)), "";
        Previous "previous" => "Previous difference", A::Git(GitAction::Next(false)), "";
        Next "next" => "Next difference", A::Git(GitAction::Next(true)), "";
        Expand "expand" => "Toggle unchanged lines", A::Git(GitAction::Expand), "";
    ]
    "Editor and navigation" => [
        Open "open" => "Go to file", A::Pick(Picker::Files), "cmd-shift-o";
        OpenAlt "open_alt" => "Go to file (alternate)", A::Pick(Picker::Files), "cmd-p";
        Recent "recent" => "Recent files, sessions, and tables", A::Pick(Picker::Recent), "cmd-e";
        ToggleWrap "toggle_wrap" => "Toggle text wrapping", A::ToggleWrap, "";
        TogglePreview "toggle_preview" => "Toggle file preview", A::Editor(EditorAction::TogglePreview), "";
        Find "find" => "Find in editor", A::Editor(EditorAction::Find), "cmd-f";
        Search "search" => "Find in files", A::Pick(Picker::Text), "cmd-shift-f";
        Line "line" => "Go to line", A::Pick(Picker::Line), "cmd-l";
        Docs "docs" => "Show documentation", A::Editor(EditorAction::Documentation), "cmd-i";
        Definition "definition" => "Go to definition", A::Editor(EditorAction::Definition), "cmd-b";
        Usages "usages" => "Find usages", A::Editor(EditorAction::FindUsages), "alt-f7";
        Reveal "reveal" => "Select opened file", A::Explorer(ExplorerAction::Reveal), "";
        Back "back" => "Back", A::Back, "alt-cmd-left";
        Forward "forward" => "Forward", A::Forward, "alt-cmd-right";
        BackAlt "back_alt" => "Back (alternate)", A::Back, "cmd-[";
        ForwardAlt "forward_alt" => "Forward (alternate)", A::Forward, "cmd-]";
        NewFile "new_file" => "New file", A::Pick(Picker::NewFile), "cmd-n";
        Save "save" => "Save all", A::Editor(EditorAction::Save), "cmd-s";
        Close "close" => "Close editor", A::Editor(EditorAction::Close), "cmd-w";
    ]
    "Git" => [
        Pulls "pull_requests" => "Pull requests", A::Panel(Panel::Pulls), "cmd-shift-p";
        CommitAlt "commit_alt" => "Commit panel (alternate)", A::Panel(Panel::Commit), "cmd-k";
        CommitMessage "commit_message" => "Commit from message field", A::Git(GitAction::Commit(false)), "cmd-enter";
        LogAlt "log_alt" => "Git log (alternate)", A::Git(GitAction::Toggle), "cmd-9";
        Menu "menu" => "Git actions", A::Git(GitAction::Menu(None)), "ctrl-.";
        History "history" => "Show history", A::Git(GitAction::History(false)), "";
        Branches "branches" => "Git branches", A::Pick(Picker::Branches), "";
        Push "push" => "Push…", A::Git(GitAction::Run(git::Operation::Push)), "cmd-shift-k";
        Pull "pull" => "Pull…", A::Git(GitAction::Run(git::Operation::Pull)), "";
        Fetch "fetch" => "Fetch", A::Git(GitAction::Execute(git::Operation::Fetch)), "";
    ]
    "Data" => [
        Source "source" => "Add data source", A::Pick(Picker::Sources), "ctrl-enter";
        Connect "connect" => "Connect SQLite", A::Sql(DatabaseAction::Connect), "";
        Create "create" => "Create SQLite database", A::Sql(DatabaseAction::Create), "";
        Query "query" => "Run SQL query", A::Sql(DatabaseAction::Query), "cmd-enter";
    ]
}

/// Only the primary binding of a command appears in Find Action.
pub fn searchable() -> impl Iterator<Item = &'static Shortcut> {
    SHORTCUTS
        .iter()
        .enumerate()
        .filter(|(index, item)| {
            !matches!(
                item.action,
                A::Pick(Picker::Actions)
                    | A::Quit
                    | A::Sql(DatabaseAction::Query)
                    | A::Git(GitAction::Commit(_))
            ) && !SHORTCUTS[..*index]
                .iter()
                .any(|other| other.action == item.action)
        })
        .map(|(_, item)| item)
}

#[cfg(test)]
mod tests {
    use super::{SHORTCUTS, searchable};
    #[test]
    fn search_lists_primary_bindings_once() {
        let ids = searchable().map(|s| s.id).collect::<Vec<_>>();
        assert!(ids.contains(&"terminal"));
        for id in [
            "shell",
            "terminal_alt",
            "query",
            "commit_message",
            "actions",
        ] {
            assert!(!ids.contains(&id));
        }
    }

    #[test]
    fn persisted_keys_are_unique() {
        let mut keys = std::collections::HashSet::new();
        for shortcut in SHORTCUTS {
            assert_eq!(shortcut.default, shortcut.default.trim());
            assert!(keys.insert(shortcut.id), "{}", shortcut.id);
        }
    }
}
