use super::*;
impl Ide {
    pub(crate) fn choices(&self, cx: &App) -> Vec<Choice> {
        use IdeCommand::*;
        let prefs = cx.global::<super::Preferences>();
        let q = self.picker.filter.read(cx).value().trim().to_lowercase();
        let Some(mode) = &self.picker.mode else {
            return vec![];
        };
        let file = |p: &PathBuf| {
            (
                name(p),
                p.strip_prefix(&self.root)
                    .unwrap_or(p)
                    .parent()
                    .unwrap_or(Path::new(""))
                    .display()
                    .to_string(),
                Editor(EditorAction::Open(p.clone(), None)),
            )
        };
        let mut choices = match mode {
            Picker::Runs => {
                let mut rows = self
                    .configurations()
                    .filter(|c| {
                        utils::fuzzy(&c.name, &q).is_some()
                            || utils::fuzzy(&c.command, &q).is_some()
                    })
                    .map(|c| {
                        (
                            c.name.clone(),
                            c.command.clone(),
                            Run(RunAction::Select(c.id.clone())),
                        )
                    })
                    .collect::<Vec<_>>();
                rows.push(choice("New configuration…", "", Run(RunAction::New)));
                if !q.is_empty() {
                    rows.sort_by_cached_key(|(name, cmd, _)| {
                        let name = utils::fuzzy(name, &q);
                        let command = utils::fuzzy(cmd, &q);
                        // Favour explicit labels over matches buried in shell commands.
                        name.into_iter()
                            .chain(command.map(|n| n + 100))
                            .min()
                            .unwrap_or(usize::MAX)
                    });
                }
                return rows;
            }
            Picker::Files => {
                if q.is_empty() {
                    return self
                        .settings
                        .recent
                        .iter()
                        .chain(
                            self.files
                                .paths
                                .iter()
                                .filter(|p| !self.settings.recent.contains(p)),
                        )
                        .take(60)
                        .map(file)
                        .collect();
                }
                let mut hits = self
                    .files
                    .paths
                    .iter()
                    .filter_map(|p| {
                        utils::fuzzy(
                            &p.strip_prefix(&self.root).unwrap_or(p).to_string_lossy(),
                            &q,
                        )
                        .map(|score| (score, p))
                    })
                    .collect::<Vec<_>>();
                hits.sort();
                return hits.into_iter().take(100).map(|(_, p)| file(p)).collect();
            }
            Picker::Text => {
                return self
                    .picker
                    .hits
                    .iter()
                    .map(|(p, line, s)| {
                        (
                            s.clone(),
                            format!("{}:{}", name(p), line + 1),
                            Editor(EditorAction::Open(
                                p.clone(),
                                Some(Position::new(*line as u32, 0)),
                            )),
                        )
                    })
                    .collect();
            }
            Picker::Usages => self
                .editor
                .usages
                .iter()
                .map(|(p, pos)| {
                    let file = p
                        .strip_prefix(&self.root)
                        .unwrap_or(p)
                        .display()
                        .to_string();
                    (
                        file,
                        format!("{}:{}", pos.line + 1, pos.character + 1),
                        Editor(EditorAction::Usage(p.clone(), *pos)),
                    )
                })
                .collect(),
            Picker::FileActions => {
                let mut rows = vec![];
                if let Page::File(p) = &self.page
                    && PreviewKind::for_path(p).is_some_and(PreviewKind::editable)
                {
                    rows.push(choice(
                        if self.editor.preview.is_some() {
                            "Edit source"
                        } else {
                            "Show preview"
                        },
                        "",
                        Editor(EditorAction::TogglePreview),
                    ));
                }
                if let Some(on) = self.wrap_enabled(cx) {
                    rows.push(choice(
                        if on {
                            "Disable Text Wrapping"
                        } else {
                            "Wrap Text"
                        },
                        "",
                        ToggleWrap,
                    ));
                }
                rows.push(choice(
                    "Reveal in Project",
                    "",
                    Explorer(ExplorerAction::Reveal),
                ));
                rows.push(choice("Close Editor", "", Editor(EditorAction::Close)));
                for (_, key, a) in &mut rows {
                    *key = self.shortcut_hint(a, cx)
                }
                rows
            }
            Picker::Recent => self.settings.recent.iter().map(file).collect(),
            Picker::Agents => [(Agent::Codex, "Codex"), (Agent::Claude, "Claude Code")]
                .into_iter()
                .filter(|(agent, _)| prefs.agent_enabled(*agent))
                .map(|(agent, label)| {
                    choice(label, "New Session", Sessions(SessionAction::New(agent)))
                })
                .collect(),
            Picker::Sessions => self
                .sessions
                .history(prefs)
                .map(|(_, c)| {
                    (
                        self.title(&c.info.id),
                        if prefs.only_agent.is_none() {
                            c.info.agent.label().into()
                        } else {
                            String::new()
                        },
                        Sessions(SessionAction::Open(c.info.id.clone())),
                    )
                })
                .collect(),
            Picker::Session(id) => {
                let mut rows = vec![
                    choice("Rename…", "", Pick(Picker::Name(id.clone()))),
                    choice(
                        if self.settings.pins.contains(id) {
                            "Unpin"
                        } else {
                            "Pin to top"
                        },
                        "",
                        Sessions(SessionAction::Pin(id.clone())),
                    ),
                    choice(
                        if self.settings.archived.contains(id) {
                            "Restore session"
                        } else {
                            "Archive in Relay"
                        },
                        "",
                        Sessions(SessionAction::Archive(id.clone())),
                    ),
                ];
                if self.terminal(id).is_some() {
                    rows.push(choice(
                        "Stop terminal",
                        "",
                        Sessions(SessionAction::Stop(id.clone())),
                    ))
                }
                rows
            }
            Picker::Conflict(p) => vec![
                choice(
                    "Copy my draft to clipboard",
                    "",
                    Editor(EditorAction::CopyDraft(p.clone())),
                ),
                choice(
                    "Discard my draft and reload from disk",
                    "",
                    Editor(EditorAction::Reload(p.clone())),
                ),
            ],
            Picker::FilterColumn | Picker::PageSize | Picker::Database(_) | Picker::Sources => {
                self.data_choices(mode)
            }
            Picker::GitRevision(_) | Picker::Messages | Picker::GitFilter(_) => {
                self.git_choices(mode)
            }
            Picker::Actions => actions::searchable()
                .filter(|s| {
                    prefs.only_agent.is_none()
                        || !matches!(
                            s.action,
                            Pick(Picker::Agents) | Sessions(SessionAction::New(_))
                        )
                })
                .map(|s| {
                    (
                        s.name.to_owned(),
                        self.shortcut_hint(&s.action, cx),
                        s.action.clone(),
                    )
                })
                .collect(),
            _ => vec![],
        };
        choices.retain(|(title, _, _)| utils::fuzzy(title, &q).is_some());
        choices
    }
}
