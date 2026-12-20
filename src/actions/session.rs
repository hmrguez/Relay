use super::*;
fn toggle(set: &mut HashSet<String>, id: String) {
    if !set.remove(&id) {
        set.insert(id);
    }
}

#[derive(Clone, PartialEq)]
pub enum SessionAction {
    New(Agent),
    Open(String),
    Pin(String),
    Archive(String),
    Stop(String),
    Attach,
    Split,
    ToggleArchived,
}
impl IdeAction for SessionAction {
    fn perform(self, ide: &mut Ide, w: &mut Window, cx: &mut Cx) {
        use SessionAction::*;
        match self {
            New(agent) => {
                if !ide.save_all(w, cx) {
                    return;
                }
                let id = uuid::Uuid::new_v4().to_string();
                let time = project::now();
                ide.chats.insert(
                    0,
                    Chat {
                        info: project::Session {
                            id: id.clone(),
                            title: format!("New {} Session", agent.label()),
                            agent,
                            time,
                            created: time,
                        },
                        terminal: None,
                        pending: true,
                    },
                );
                ide.show_archived = false;
                ide.session(id, w, cx)
            }
            Open(id) => ide.session(id, w, cx),
            ToggleArchived => ide.show_archived = !ide.show_archived,
            Pin(id) => {
                toggle(&mut ide.settings.pins, id);
                ide.sort_chats();
                ide.persist()
            }
            Archive(id) => {
                toggle(&mut ide.settings.archived, id);
                ide.persist()
            }
            Stop(id) => {
                if let Some(c) = ide.chats.iter_mut().find(|c| c.info.id == id) {
                    c.terminal = None
                }
                if ide.last_agent.as_ref() == Some(&id) {
                    ide.split = false
                }
                ide.focus_page(w, cx)
            }
            Split => {
                ide.split = !ide.split_visible();
                if ide.split {
                    if !matches!(ide.page, Page::File(_) | Page::Review) && ide.last_agent.is_some()
                    {
                        if let Some(path) = ide.settings.recent.first().cloned() {
                            ide.open(path, None, w, cx)
                        } else {
                            ide.pick(Picker::Files, w, cx)
                        }
                    } else if ide.last_agent.is_none() {
                        ide.pick(Picker::Agents, w, cx)
                    }
                } else {
                    ide.focus_page(w, cx)
                }
            }
            Attach => {
                if let Page::File(p) = &ide.page
                    && let Some(id) = &ide.last_agent
                    && let Some(t) = ide.terminal(id)
                {
                    let pos = ide.buffers[p].input.read(cx).cursor_position();
                    t.read(cx).paste(format!(
                        "@{}:{} ",
                        p.strip_prefix(&ide.root).unwrap_or(p).display(),
                        pos.line + 1
                    ));
                    w.focus(&t.read(cx).focus);
                    ide.split = true
                } else {
                    ide.status = "Open a file and an agent session first".into()
                }
            }
        }
    }
}
