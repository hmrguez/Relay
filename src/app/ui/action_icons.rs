use super::*;

// Use the action itself in menus. Ordering, localized titles and shortcuts
// can change independently of the glyph.
pub(super) fn command(action: &A) -> &'static str {
    match action {
        A::Preferences => "settings",
        A::Maximize => "maximize",
        A::CycleFocus(_) => "layout-dashboard",
        A::Panel(Panel::Agents) | A::Sessions(SessionAction::Open(_)) => "agents",
        A::Panel(Panel::Files) | A::Explorer(ExplorerAction::Toggle(_)) => "folder",
        A::Panel(Panel::Commit) => "commit",
        A::Panel(Panel::Hidden) => "panel-left-close",
        A::Explorer(ExplorerAction::Reveal) => "target",
        A::Explorer(ExplorerAction::Collapse) => "chevrons-up-down",
        A::Project | A::Sql(DatabaseAction::Connect) => "folder-open",
        A::Review => "review",
        A::Back => "arrow-left",
        A::Forward => "arrow-right",
        A::Quit => "power",
        A::Refresh
        | A::Data(SourceAction::Refresh)
        | A::Sql(DatabaseAction::RefreshTable)
        | A::Editor(EditorAction::Reload(_)) => "refresh",
        A::Editor(EditorAction::Save) | A::Data(SourceAction::Save(_)) => "save",
        A::Editor(EditorAction::Documentation) => "book-open",
        A::Editor(EditorAction::Definition) => "external-link",
        A::Editor(EditorAction::TogglePreview) => "eye",
        A::Editor(EditorAction::CopyDraft(_)) => "copy",
        A::Editor(EditorAction::Close) | A::Terminal(ShellAction::Close(_)) => "close",
        A::Editor(EditorAction::Open(..) | EditorAction::Usage(..)) => "file",
        A::Sessions(SessionAction::New(Agent::Claude)) => "claude",
        A::Sessions(SessionAction::New(Agent::Codex)) => "codex",
        A::Sessions(SessionAction::Split) => "split",
        A::Sessions(SessionAction::Attach) => "attach",
        A::Sessions(SessionAction::Pin(_)) => "star",
        A::Sessions(SessionAction::Archive(_) | SessionAction::ToggleArchived) => "inbox",
        A::Sessions(SessionAction::Stop(_)) => "circle-x",
        A::Sessions(SessionAction::NewDefault)
        | A::Pick(Picker::Agents | Picker::Name(_))
        | A::Run(RunAction::Edit(_) | RunAction::EditSelected) => "compose",
        A::Data(SourceAction::Form(sources::Kind::S3, _)) => "bucket",
        A::Data(SourceAction::Forget(_)) | A::Sql(DatabaseAction::Forget(_)) => "delete",
        A::Data(SourceAction::Upload) => "upload",
        A::Data(SourceAction::Download(_)) => "arrow-down",
        A::Data(SourceAction::Folder(_)) => "folder",
        A::Data(SourceAction::Console)
        | A::Sql(DatabaseAction::OpenConsole(_))
        | A::Terminal(_) => "square-terminal",
        A::Sql(
            DatabaseAction::FilterColumn(_)
            | DatabaseAction::PageSize(_)
            | DatabaseAction::Preview(_),
        ) => "frame",
        A::Sql(DatabaseAction::Query) => "play",
        A::Sql(_) | A::Data(_) | A::Pick(Picker::Sources | Picker::Database(_)) => "db",
        A::Run(RunAction::Stop | RunAction::StopTab(_)) => "stop",
        A::Run(RunAction::New) => "plus",
        A::Run(RunAction::Shortcut(_)) => "keyboard",
        A::Run(_) => "play",
        A::Pick(Picker::Runs) => "settings-2",
        A::Pick(Picker::Branches | Picker::BranchActions(_)) => "branch",
        A::Pick(Picker::NewBranch) => "new-branch",
        A::Pick(Picker::NewFile) => "new-file",
        A::Pick(Picker::Recent | Picker::Messages) => "history",
        A::Pick(Picker::Line) => "line",
        A::Pick(Picker::Actions | Picker::FileActions | Picker::Session(_)) => "ellipsis",
        A::Git(g) => git_action(g),
        A::Editor(EditorAction::Find | EditorAction::FindUsages) | A::Pick(_) => "search",
    }
}

fn git_action(action: &GitAction) -> &'static str {
    use GitAction::*;
    match action {
        Toggle | Filter(_) | More => "git-log",
        History(_) => "history",
        Branches | Menu(_) => "branch",
        Refresh => "refresh",
        Console(_) => "square-terminal",
        Commit(_) | CommitFile | Amend | Select(_) => "commit",
        Check(_) | Group(_) => "check",
        Fold(_) => "chevrons-up-down",
        Diff(..) | CompareFile(..) | FileDiff => "review",
        Next(true) => "arrow-down",
        Next(false) => "arrow-up",
        ToggleDiff(_) => "split",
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
        Worktree(..) => "folder",
        Merge(_) => "merge",
        Rebase(_) | SwitchRebase(..) => "rebase",
        Pull | SwitchUpdate(_) => "pull",
        Push | PushBranch(_) | Commit { push: true, .. } => "push",
        Stash => "stash",
        Apply => "unstash",
        CherryPick(_) | Commit { .. } => "commit",
        Revert(_) | Restore(_) => "undo-2",
        Fetch => "fetch",
        Stage(_) => "plus",
        Unstage(_) => "minus",
    }
}
