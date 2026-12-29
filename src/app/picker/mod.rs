use super::*;
mod choices;
mod data;
mod recent;
mod sessions;
mod state;
pub(super) use state::PickerState;
mod git_choices;
use std::path::Component;

pub(super) const LOG_DATES: [(&str, &str); 4] = [
    ("Last day", "1 day ago"),
    ("Last week", "1 week ago"),
    ("Last month", "1 month ago"),
    ("Last year", "1 year ago"),
];

#[derive(Clone, PartialEq, Eq)]
pub enum Picker {
    Runs,
    Sources,
    Database(DatabaseTarget),
    PageSize,
    FilterColumn,
    Files,
    Recent,
    FileActions,
    Text,
    Usages,
    Line,
    Sessions,
    Name(String),
    NewFile,
    Actions,
    Agents,
    Session(String),
    NewSessionFolder(Option<String>),
    RenameSessionFolder(String),
    MoveSession(String),
    SessionFolder(String),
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
pub(super) type Choice = (String, String, IdeCommand);
fn choice(label: &str, key: &str, a: IdeCommand) -> Choice {
    (label.into(), key.into(), a)
}
impl Ide {
    pub(super) fn pick(&mut self, mode: Picker, w: &mut Window, cx: &mut Cx) {
        if matches!(mode, Picker::Files | Picker::Text) {
            self.refresh(cx)
        }
        if mode == Picker::Runs {
            self.shells.scripts = project::scripts(&self.root);
        }
        let init = match &mode {
            Picker::Name(id) => self.title(id),
            Picker::RenameSessionFolder(name) => name.clone(),
            _ => String::new(),
        };
        self.picker.anchor = None;
        self.picker.branches.reset();
        if mode == Picker::Branches {
            self.picker.branches.collapse_default_groups();
        }
        if let Picker::WorkingFiles(base) = &mode {
            self.working_files(base.clone(), cx);
        }
        self.picker.filter.update(cx, |s, cx| {
            s.set_placeholder(
                match mode {
                    Picker::Runs => "Choose run configuration…",
                    Picker::Line => "42 or 42:8",
                    Picker::Files => "File name or path…",
                    Picker::Text => "Search project text…",
                    Picker::Agents => "Choose agent…",
                    Picker::FileActions => "Editor actions…",
                    Picker::Session(_) => "Session actions…",
                    Picker::SessionFolder(_) => "Folder actions…",
                    Picker::MoveSession(_) => "Move to folder…",
                    Picker::NewSessionFolder(_) | Picker::RenameSessionFolder(_) => "Folder name…",
                    Picker::FilterColumn => "Find a column…",
                    Picker::PageSize => "Rows per page…",
                    Picker::Database(_) => "Data source actions…",
                    Picker::Sources => "Add data source…",
                    Picker::GitRevision(_) => "Commit actions…",
                    Picker::BranchActions(_) => "Branch actions…",
                    Picker::Branches => "Search branches and actions…",
                    Picker::WorkingFiles(_) => "Filter changed files…",
                    Picker::BranchPrompt(ui::branches::Prompt::Worktree(_)) => {
                        "Absolute path for the new worktree…"
                    }
                    Picker::NewBranch | Picker::BranchPrompt(_) => "Branch name…",
                    _ => "",
                },
                w,
                cx,
            );
            s.set_value(init, w, cx);
            s.focus(w, cx)
        });
        self.picker.hits.clear();
        self.picker.searching = false;
        self.picker.search_id += 1;
        self.picker.results_scroll = ScrollHandle::new();
        self.picker.selected = 0;
        let git = matches!(mode, Picker::Branches | Picker::Messages);
        self.picker.mode = Some(mode);
        if git {
            self.git_refresh(false, cx)
        }
        cx.notify()
    }
    pub(super) fn search(&mut self, cx: &mut Cx) {
        self.picker.search_id += 1;
        let id = self.picker.search_id;
        let q = self.picker.filter.read(cx).value().to_string();

        self.picker.hits.clear();
        self.picker.searching = false;
        if q.is_empty() {
            return;
        }
        self.picker.searching = true;
        let paths = self.files.paths.clone();
        let prefs = &cx.global::<Preferences>().behavior;
        let delay = Duration::from_millis(prefs.search_ms.into());
        let options = project::SearchOptions {
            match_case: prefs.match_case,
            max_bytes: u64::from(prefs.search_mb) * 1_000_000,
            limit: prefs.search_limit.into(),
            snippet: prefs.snippet_length.into(),
        };
        cx.spawn(async move |weak, cx| {
            Timer::after(delay).await;
            if weak
                .update(cx, |v, _| v.picker.search_id == id)
                .unwrap_or(false)
            {
                let hits = cx
                    .background_executor()
                    .spawn(async move { project::search(&paths, &q, options) })
                    .await;
                let _ = weak.update(cx, |v, cx| {
                    if v.picker.search_id == id {
                        v.picker.searching = false;
                        v.picker.hits = hits;
                        cx.notify()
                    }
                });
            }
        })
        .detach()
    }
    pub(super) fn confirm(&mut self, w: &mut Window, cx: &mut Cx) {
        let q = self.picker.filter.read(cx).value().trim().to_string();
        match self.picker.mode.clone() {
            Some(Picker::Name(id)) if !q.is_empty() => {
                self.settings.names.insert(id, q);
                self.persist()
            }
            Some(mode @ (Picker::NewSessionFolder(_) | Picker::RenameSessionFolder(_))) => {
                if let Err(message) = self.save_session_folder(mode, &q) {
                    self.status = message.into();
                    cx.notify();
                    return;
                }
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
                if let Some((_, _, a)) = self.choices(cx).get(self.picker.selected) {
                    self.act(a.clone(), w, cx)
                }
                return;
            }
        }
        self.picker.mode = None;
        self.focus_page(w, cx);
        cx.notify()
    }
}

impl Ide {
    fn recovery_choices(path: &Path) -> Vec<Choice> {
        use EditorAction::*;
        let item = |title: &str, action: fn(PathBuf) -> EditorAction| {
            choice(title, "", IdeCommand::Editor(action(path.to_owned())))
        };
        let mut rows = vec![
            item("Copy my draft to clipboard", CopyDraft),
            item("Save draft as…", SaveAs),
        ];
        if path
            .symlink_metadata()
            .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
        {
            rows.push(item("Recreate the missing file", Recreate));
        } else {
            rows.push(item("Discard my draft and reload from disk", Reload));
        }
        rows.push(item("Discard draft and close…", Discard));
        rows
    }
}
