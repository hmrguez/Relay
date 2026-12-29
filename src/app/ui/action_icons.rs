use super::*;

// Use the action itself in menus. Ordering, localized titles and shortcuts
// can change independently of the glyph.
pub(super) fn command(action: &A) -> &'static str {
    match action {
        A::Preferences => "settings",
        A::ToggleWrap => "wrap",
        A::Maximize => "maximize",
        A::CycleFocus(_) => "layout-dashboard",
        A::Panel(Panel::Agents) | A::Sessions(SessionAction::Open(_)) => "agents",
        A::Panel(Panel::Files) | A::Explorer(ExplorerAction::Toggle(_)) => "folder",
        A::Panel(Panel::Pulls) => "pull-request",
        A::Panel(Panel::Commit) => "commit",
        A::Panel(Panel::Hidden) => "panel-left-close",
        A::Explorer(ExplorerAction::Reveal) => "target",
        A::Explorer(ExplorerAction::Collapse) => "collapse-all",
        A::Project => "folder-open",
        A::Review => "review",
        A::Back => "arrow-left",
        A::Forward => "arrow-right",
        A::Quit => "power",
        A::CheckUpdates
        | A::Refresh
        | A::Data(SourceAction::Refresh)
        | A::Sql(DatabaseAction::RefreshTable)
        | A::Editor(EditorAction::Reload(_)) => "refresh",
        A::Editor(EditorAction::Discard(_)) => "delete",
        A::Editor(EditorAction::Save | EditorAction::SaveAs(_) | EditorAction::Recreate(_))
        | A::Data(SourceAction::Save(_)) => "save",
        A::Editor(EditorAction::Documentation) => "book-open",
        A::Editor(EditorAction::Definition) => "external-link",
        A::Editor(EditorAction::TogglePreview) => "eye",
        A::Editor(EditorAction::CopyDraft(_)) => "copy",
        A::Editor(EditorAction::Close) | A::Terminal(ShellAction::Close(_)) => "close",
        A::Editor(EditorAction::Open(..) | EditorAction::Usage(..)) => "file",
        A::Sessions(SessionAction::New(Agent::Claude)) => "claude",
        A::Sessions(SessionAction::New(Agent::Codex)) => "codex",
        A::Sessions(SessionAction::ToggleTranscript(_)) => "book-open",
        A::Sessions(SessionAction::Split) => "split",
        A::Sessions(SessionAction::Attach) => "attach",
        A::Sessions(SessionAction::MoveToFolder(_, Some(_)) | SessionAction::ToggleFolder(_)) => {
            "folder"
        }
        A::Sessions(SessionAction::MoveToFolder(_, None)) => "minus",
        A::Sessions(SessionAction::RemoveFolder(_)) => "delete",
        A::Sessions(SessionAction::Pin(_)) => "star",
        A::Sessions(SessionAction::Archive(_) | SessionAction::ToggleArchived) => "inbox",
        A::Sessions(SessionAction::Stop(_)) => "circle-x",
        A::Sessions(SessionAction::NewDefault)
        | A::Run(RunAction::Edit(_) | RunAction::EditSelected) => "compose",
        A::Data(SourceAction::Form(sources::Kind::S3, _)) => "bucket",
        A::Data(SourceAction::ClearPassword | SourceAction::Forget(_))
        | A::Sql(DatabaseAction::Forget(_)) => "delete",
        A::Data(SourceAction::Upload) => "upload",
        A::Data(SourceAction::Download(_)) => "download",
        A::Data(SourceAction::Folder(_)) => "folder",
        A::Data(SourceAction::Cancel) => "close",
        A::Data(SourceAction::More) => "ellipsis",
        A::Data(SourceAction::ToggleChildren) => "chevron-right",
        A::Data(SourceAction::Schema(_)) => "folder",
        A::Data(SourceAction::Console) | A::Sql(DatabaseAction::OpenConsole(_)) => "sql-console",
        A::Terminal(ShellAction::New) => "plus",
        A::Terminal(ShellAction::Toggle | ShellAction::Select(_)) => "square-terminal",
        A::Sql(DatabaseAction::FilterColumn(_)) => "filter",
        A::Sql(DatabaseAction::PageSize(_) | DatabaseAction::PageOffset(_)) => "frame",
        A::Sql(DatabaseAction::Preview(rel) | DatabaseAction::OpenTable(_, rel)) => {
            match rel.kind {
                crate::database::RelationKind::Columns => "columns",
                crate::database::RelationKind::Table => "frame",
                crate::database::RelationKind::View => "eye",
            }
        }
        A::Sql(DatabaseAction::Create) => "new-db",
        A::Sql(DatabaseAction::ToggleWrites) => "compose",
        A::Sql(DatabaseAction::Query) => "play",
        A::Sql(DatabaseAction::Toggle | DatabaseAction::Open(_) | DatabaseAction::Connect)
        | A::Data(SourceAction::Form(..) | SourceAction::Open(_)) => "db",
        A::Run(RunAction::Stop | RunAction::StopTab(_)) => "stop",
        A::Run(RunAction::New) => "plus",
        A::Run(RunAction::RerunFailed(_)) => "refresh",
        A::Run(RunAction::Shortcut(_)) => "keyboard",
        A::Run(RunAction::Start | RunAction::Launch(_) | RunAction::Select(_)) => "play",
        A::Pick(mode) => picker(mode),
        A::Git(g) => git_action(g),
        A::Editor(EditorAction::Find | EditorAction::FindUsages) => "search",
    }
}

pub(super) fn picker(mode: &Picker) -> &'static str {
    use branches::Prompt;
    match mode {
        Picker::Agents | Picker::Name(_) | Picker::RenameSessionFolder(_) => "compose",
        Picker::NewSessionFolder(_) => "folder-plus",
        Picker::MoveSession(_) | Picker::SessionFolder(_) => "folder",
        Picker::FilterColumn | Picker::GitFilter(_) => "filter",
        Picker::PageSize => "frame",
        Picker::Sources => "new-db",
        Picker::Database(_) => "db",
        Picker::Usages => "search",
        Picker::Runs => "settings-2",
        Picker::Branches | Picker::BranchActions(_) => "branch",
        Picker::NewBranch | Picker::BranchPrompt(Prompt::Create(_)) => "new-branch",
        Picker::BranchPrompt(Prompt::Rename(_)) => "compose",
        Picker::BranchPrompt(Prompt::Worktree(_)) => "worktree",
        Picker::WorkingFiles(_) | Picker::Conflict(_) => "review",
        Picker::GitRevision(_) => "commit",
        Picker::Sessions => "agents",
        Picker::Files => "find-file",
        Picker::Text => "find-text",
        Picker::NewFile => "new-file",
        Picker::Recent => "history",
        Picker::Messages => "messages",
        Picker::Line => "line",
        Picker::Actions => "command",
        Picker::FileActions | Picker::Session(_) => "ellipsis",
    }
}

fn git_action(action: &GitAction) -> &'static str {
    use GitAction::*;
    match action {
        Guided(_) => "review",
        Pull(_) => "pull-request",
        Toggle | Filter(_) | More => "git-log",
        History(_) => "file-history",
        Branches | Menu(_) => "branch",
        Refresh => "refresh",
        Console(true) => "square-terminal",
        Console(false) => "git-log",
        Commit(true) => "push",
        Commit(false) | CommitFile | Amend | Select(_) => "commit",
        Check(_) | Group(_) => "check",
        Fold(_) => "collapse-all",
        ReviewRange(_) | Diff(..) | CompareFile(..) | FileDiff => "review",
        Next(true) => "arrow-down",
        Next(false) => "arrow-up",
        ToggleDiff(false) => "split",
        ToggleDiff(true) => "unified",
        Expand => "unfold-lines",
        Blame => "user",
        Copy(_) => "copy",
        Message(_) => "compose",
        Run(op) | Execute(op) => operation(op),
        CloseMenu => "close",
    }
}

pub(super) fn operation(op: &git::Operation) -> &'static str {
    use git::Operation::*;
    match op {
        Switch(_, true) | CreateFrom(..) => "new-branch",
        Switch(_, false) | Track(_) | Detach(_) => "branch",
        Rename(..) => "compose",
        Delete(_) => "delete",
        Worktree(..) => "worktree",
        Merge(_) => "merge",
        Rebase(_) | SwitchRebase(..) => "rebase",
        Pull | SwitchUpdate(_) => "pull",
        Push | PushBranch(_) | RetryPush(_) | Commit { push: true, .. } => "push",
        Stash => "stash",
        Apply => "unstash",
        CherryPick(_) => "cherry-pick",
        Commit { .. } => "commit",
        Revert(_) | Restore(_) => "undo-2",
        Fetch => "fetch",
        Stage(_) => "plus",
        Unstage(_) => "minus",
    }
}
