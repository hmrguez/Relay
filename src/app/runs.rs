use super::*;
use project::RunConfig;
use shells::ShellTab;
use ui::dialogs::Body;
pub(super) mod results;

#[derive(Clone, PartialEq)]
pub enum RunAction {
    Start,
    Stop,
    New,
    EditSelected,
    Select(String),
    Edit(String),
    Shortcut(String),
    Launch(String),
    RerunFailed(String),
    StopTab(usize),
}

impl IdeAction for RunAction {
    fn perform(self, ide: &mut Ide, w: &mut Window, cx: &mut Cx) {
        use RunAction::*;
        match self {
            New => ide.edit_run(None, w, cx),
            Edit(id) => ide.edit_run(Some(&id), w, cx),
            Shortcut(id) => ide.record_run_key(&id, w, cx),
            EditSelected => {
                let id = ide.settings.selected_run.clone();
                ide.edit_run(id.as_deref(), w, cx);
            }
            Select(id) => {
                ide.settings.selected_run = Some(id.clone());
                ide.persist();
                if let Some(i) = ide.run_tab(&id) {
                    ide.reveal_run(i, w, cx);
                }
            }
            Start => {
                if let Some(id) = ide.settings.selected_run.clone()
                    && ide.configuration(&id).is_some()
                {
                    ide.launch(&id, w, cx)
                } else {
                    ide.pick(Picker::Runs, w, cx)
                }
            }
            Launch(id) => ide.launch(&id, w, cx),
            RerunFailed(id) => ide.launch_run(&id, true, w, cx),
            Stop => {
                if let Some(i) = ide
                    .settings
                    .selected_run
                    .as_deref()
                    .and_then(|id| ide.run_tab(id))
                    && !ide.shells.tabs[i].term.read(cx).ended()
                {
                    StopTab(i).perform(ide, w, cx);
                } else {
                    ide.status = "The selected configuration isn’t running.".into();
                }
            }
            StopTab(i) => {
                if let Some(tab) = ide.shells.tabs.get(i)
                    && let Err(e) = tab.term.update(cx, |t, _| t.stop())
                {
                    ide.status = format!("Couldn’t stop the run · {e}");
                }
            }
        }
    }
}

impl Ide {
    pub(super) fn configurations(&self) -> impl Iterator<Item = &RunConfig> {
        self.settings.runs.iter().chain(&self.shells.scripts)
    }

    pub(super) fn configuration(&self, id: &str) -> Option<&RunConfig> {
        self.configurations().find(|c| c.id == id)
    }

    pub(super) fn run_tab(&self, id: &str) -> Option<usize> {
        self.shells
            .tabs
            .iter()
            .position(|tab| tab.run.as_ref().is_some_and(|c| c.id == id))
    }

    fn reveal_run(&mut self, i: usize, w: &mut Window, cx: &App) {
        if self.zoom != Some(ui::layout::Area::Shell) {
            self.zoom = None;
        }
        self.vcs.visible = false;
        self.shells.selected = i;
        self.shells.visible = true;
        self.shells.scroll.scroll_to_item(i);
        w.focus(&self.shells.tabs[i].term.read(cx).focus)
    }

    pub(super) fn launch(&mut self, id: &str, w: &mut Window, cx: &mut Cx) {
        self.launch_run(id, false, w, cx)
    }

    fn launch_run(&mut self, id: &str, retry: bool, w: &mut Window, cx: &mut Cx) {
        let index = self.run_tab(id);
        if let Some(i) = index
            && !self.shells.tabs[i].term.read(cx).ended()
        {
            self.settings.selected_run = Some(id.into());
            self.persist();
            self.reveal_run(i, w, cx);
            return;
        }
        if !self.save_all(w, cx) {
            return;
        }
        if id.starts_with("script:") {
            self.shells.scripts = project::scripts(&self.root);
        }
        let Some(config) = self.configuration(id).cloned() else {
            self.status = "Configuration unavailable. Choose another run configuration.".into();
            self.pick(Picker::Runs, w, cx);
            return;
        };
        let Ok(path) = config.cwd(&self.root) else {
            self.status = format!("Working directory not found · {}", config.directory);
            return;
        };
        let env = match config.environment(&path) {
            Ok(env) => env,
            Err(error) => {
                self.status = format!("{error} · {}", config.env_file);
                return;
            }
        };
        let (reporter, extra) = match self.test_arguments(&config, &path, retry, cx) {
            Ok(plan) => plan,
            Err(message) => {
                self.status = message.into();
                return;
            }
        };
        let (program, args) = config.test_invocation(&self.root, &path, &extra);
        let term = match Terminal::spawn_run(&path, &program, &args, &env, cx) {
            Ok(t) => t,
            Err(e) => {
                self.status = format!("Couldn’t run {} · {e}", config.name);
                return;
            }
        };
        cx.subscribe(&term, |_, _, _: &terminal::Exited, cx| cx.notify())
            .detach();
        self.settings.selected_run = Some(config.id.clone());
        self.persist();
        let tab = ShellTab {
            results: reporter.map(|r| self.watch_results(term.entity_id(), r, cx)),
            term,
            run: Some(config),
        };
        let i = index.unwrap_or(self.shells.tabs.len());
        if index.is_some() {
            self.shells.tabs[i] = tab;
        } else {
            self.shells.tabs.push(tab);
        }
        self.reveal_run(i, w, cx)
    }

    fn edit_run(&mut self, id: Option<&str>, w: &mut Window, cx: &mut Cx) {
        let original = id.and_then(|id| self.configuration(id));
        let form = RunForm::new(original, w, cx);
        let focus = form.fields[0].focus_handle(cx);
        self.show_dialog(Body::Run(Box::new(form)), w, cx);
        w.focus(&focus);
    }
}

pub(super) struct RunForm {
    pub(super) id: Option<String>,
    pub(super) fields: [Field; 4],
    pub(super) preset_subscription: Option<Subscription>,
    pub(super) error: String,
    pub(super) deleting: bool,
}

impl RunForm {
    fn new(original: Option<&RunConfig>, w: &mut Window, cx: &mut Cx) -> Self {
        let c = original.cloned().unwrap_or_default();
        let id = original.filter(|r| !r.script()).map(|r| r.id.clone());
        let fields = [
            (c.name, "Development server"),
            (c.command, "npm run dev"),
            (c.directory, "Project root"),
            (c.env_file, "Optional · .env.test"),
        ]
        .map(|(value, hint)| {
            cx.new(|cx| {
                InputState::new(w, cx)
                    .placeholder(hint)
                    .default_value(value)
            })
        });
        Self {
            id,
            fields,
            preset_subscription: None,
            error: String::new(),
            deleting: false,
        }
    }

    pub(super) fn config(&self, cx: &App) -> RunConfig {
        let value = |i: usize| self.fields[i].read(cx).value().trim().to_owned();
        RunConfig {
            id: self
                .id
                .clone()
                .unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
            name: value(0),
            command: value(1),
            directory: value(2),
            env_file: value(3),
            package_manager: None,
        }
    }
}

#[cfg(test)]
mod tests;
