use super::{Cx, Ide, IdeAction, IdeCommand, Picker};
use crate::{
    app::{Page, Preferences},
    project::Agent,
};
use gpui::Window;
use std::collections::HashSet;
fn toggle(set: &mut HashSet<String>, id: String) {
    if !set.remove(&id) {
        set.insert(id);
    }
}

impl IdeCommand {
    pub fn new_session(prefs: &Preferences) -> Self {
        if prefs.only_agent.is_some() {
            Self::Sessions(SessionAction::NewDefault)
        } else {
            Self::Pick(Picker::Agents)
        }
    }
}

#[derive(Clone, PartialEq)]
pub enum SessionAction {
    NewDefault,
    New(Agent),
    Open(String),
    Pin(String),
    MoveToFolder(String, Option<String>),
    ToggleFolder(String),
    RemoveFolder(String),
    Archive(String),
    Stop(String),
    ToggleTranscript(String),
    Attach,
    Split,
    ToggleArchived,
}
impl IdeAction for SessionAction {
    fn perform(self, ide: &mut Ide, w: &mut Window, cx: &mut Cx) {
        use SessionAction::*;
        match self {
            NewDefault => {
                let agent = cx.global::<Preferences>().default_agent(ide.settings.agent);
                New(agent).perform(ide, w, cx)
            }
            New(agent) => {
                if !cx.global::<Preferences>().agent_enabled(agent) || !ide.save_all(w, cx) {
                    return;
                }
                ide.new_session(agent, w, cx)
            }
            Open(id) => ide.session(id, w, cx),
            ToggleArchived => ide.sessions.show_archived = !ide.sessions.show_archived,
            MoveToFolder(id, folder) => {
                ide.settings.move_session(&id, folder.as_deref());
                ide.persist()
            }
            ToggleFolder(name) => {
                if let Some(folder) = ide
                    .settings
                    .session_folders
                    .iter_mut()
                    .find(|f| f.name == name)
                {
                    folder.collapsed = !folder.collapsed;
                    ide.persist()
                }
            }
            RemoveFolder(name) => {
                ide.settings.session_folders.retain(|f| f.name != name);
                ide.persist()
            }
            Pin(id) => {
                toggle(&mut ide.settings.pins, id);
                ide.sort_chats();
                ide.persist()
            }
            Archive(id) => {
                toggle(&mut ide.settings.archived, id);
                ide.persist()
            }
            ToggleTranscript(id) => {
                if let Some(chat) = ide.sessions.chats.iter_mut().find(|c| c.info.id == id) {
                    chat.transcript.terminal_only = !chat.transcript.terminal_only;
                    if let Some(focus) = ide.session_focus(&id, cx) {
                        w.focus(&focus);
                    }
                }
            }
            Stop(id) => {
                if let Some(c) = ide.sessions.chats.iter_mut().find(|c| c.info.id == id) {
                    c.stop()
                }
                if ide.sessions.last_agent.as_ref() == Some(&id) {
                    ide.sessions.split = false
                }
                ide.focus_page(w, cx)
            }
            Split => {
                ide.sessions.split = !ide.split_visible();
                if ide.sessions.split {
                    if !matches!(ide.page, Page::File(_) | Page::Review)
                        && ide.sessions.last_agent.is_some()
                    {
                        if let Some(path) = ide.settings.recent.first().cloned() {
                            ide.open(path, None, w, cx)
                        } else {
                            ide.pick(Picker::Files, w, cx)
                        }
                    } else if ide.sessions.last_agent.is_none() {
                        ide.act(IdeCommand::Pick(Picker::Agents), w, cx)
                    }
                } else {
                    ide.focus_page(w, cx)
                }
            }
            Attach => {
                if let Page::File(p) = &ide.page
                    && let Some(id) = &ide.sessions.last_agent
                    && let Some(t) = ide.terminal(id).cloned()
                {
                    let line = ide
                        .editor
                        .raw_buffer(p)
                        .map(|b| b.input.read(cx).cursor_position().line + 1);
                    let input = ide
                        .sessions
                        .chats
                        .iter()
                        .find(|c| &c.info.id == id)
                        .and_then(|c| c.draft(cx))
                        .map(|d| d.input.clone());
                    ide.sessions.split = true;
                    if let Some(input) = input {
                        let file = p.clone();
                        ide.attach_files(&input, std::slice::from_ref(&file), line, w, cx);
                    } else {
                        let line = line.map(|n| format!(":{n}")).unwrap_or_default();
                        t.read(cx).paste(format!(
                            "@{}{line} ",
                            p.strip_prefix(&ide.root).unwrap_or(p).display()
                        ));
                        w.focus(&t.read(cx).focus);
                    }
                } else {
                    ide.status = "Open a file and an agent session first".into()
                }
            }
        }
    }
}
