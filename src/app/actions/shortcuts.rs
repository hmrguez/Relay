use super::{
    DatabaseAction, EditorAction, GitAction, Ide, IdeCommand, Panel, Picker, RunAction, SHORTCUTS,
    SessionAction, ShellAction, Shortcut,
};
use crate::app::{Page, Preferences, ui::layout::Area};
use IdeCommand as A;
use gpui::{App, Focusable, Keystroke, Window};
pub fn chord(k: &Keystroke) -> String {
    let mut key = k.clone();
    key.modifiers.function = false;
    if key.key == "period" {
        key.key = ".".into()
    }
    key.unparse()
}
pub fn display(key: &str) -> String {
    let Ok(k) = Keystroke::parse(key) else {
        return String::new();
    };
    let m = k.modifiers;
    let mut s = String::new();
    for (on, label) in [
        (m.control, "⌃"),
        (m.alt, "⌥"),
        (m.shift, "⇧"),
        (m.platform, "⌘"),
    ] {
        if on {
            s.push_str(label)
        }
    }
    s.push_str(match k.key.as_str() {
        "enter" => "↩",
        "left" => "←",
        "right" => "→",
        "up" => "↑",
        "down" => "↓",
        "space" => "Space",
        _ => return s + &k.key.to_uppercase(),
    });
    s
}
pub fn hint(a: &A, cx: &App) -> String {
    binding_hint(a, cx, |_| true)
}

fn binding_hint(a: &A, cx: &App, active: impl Fn(&Shortcut) -> bool) -> String {
    let prefs = cx.global::<Preferences>();
    SHORTCUTS
        .iter()
        .find(|s| {
            let matches = &s.action == a
                || (s.action == A::Pick(Picker::Agents) && &A::new_session(prefs) == a);
            matches && !prefs.key(s).is_empty() && active(s)
        })
        .map(|s| display(prefs.key(s)))
        .unwrap_or_default()
}
fn sessions_visible(panel: Panel, zoom: Option<Area>) -> bool {
    panel == Panel::Agents && matches!(zoom, None | Some(Area::Sidebar))
}

impl Shortcut {
    pub fn label(&self, prefs: &Preferences) -> Option<&'static str> {
        match self.action {
            A::Git(GitAction::Guided(_)) if !prefs.behavior.review_groups => None,
            // Keep an existing dedicated binding editable when it still works.
            A::Sessions(SessionAction::New(agent)) if prefs.only_agent.is_some() => {
                (prefs.agent_enabled(agent) && !prefs.key(self).is_empty()).then_some(self.name)
            }
            A::Pick(Picker::Agents) if prefs.only_agent.is_some() => {
                Some("New session (alternate)")
            }
            _ => Some(self.name),
        }
    }

    // Distinct bindings stay global. Only a shared key depends on the sidebar.
    fn active_in_panel(&self, sessions: bool, prefs: &Preferences) -> bool {
        let preferred = match self.action {
            A::Git(GitAction::Guided(_)) => return prefs.behavior.review_groups,
            A::Sessions(SessionAction::New(agent)) => return prefs.agent_enabled(agent),
            A::Sessions(SessionAction::NewDefault) => sessions,
            A::Pick(Picker::NewFile) => !sessions,
            _ => return true,
        };
        preferred
            || !SHORTCUTS
                .iter()
                .any(|other| self.can_share_with(other.id) && prefs.key(other) == prefs.key(self))
    }
}

#[derive(Default)]
struct ShortcutContext {
    sessions: bool,
    committing: bool,
    query: bool,
    database: bool,
    review: bool,
}

impl ShortcutContext {
    fn resolve(&self, value: &str, prefs: &Preferences) -> Option<A> {
        SHORTCUTS
            .iter()
            .find(|s| {
                prefs.key(s) == value
                    && s.active_in_panel(self.sessions, prefs)
                    && self.accepts(&s.action)
            })
            .map(|s| s.action.clone())
    }

    fn accepts(&self, action: &A) -> bool {
        match action {
            A::Git(GitAction::Commit(false)) => self.committing,
            A::Sql(DatabaseAction::Query) => !self.committing && self.query,
            A::Pick(Picker::Sources) => self.database,
            A::Git(GitAction::Guided(_) | GitAction::Expand | GitAction::Next(_)) => self.review,
            _ => true,
        }
    }
}

impl Ide {
    pub fn run_shortcut_hint(&self, id: &str, cx: &App) -> Option<String> {
        let key = self.settings.run_keys.get(id)?;
        cx.global::<Preferences>().check_key(None, key).ok()?;
        Some(display(key))
    }

    pub fn shortcut_hint(&self, action: &A, cx: &App) -> String {
        binding_hint(action, cx, |s| {
            s.active_in_panel(
                sessions_visible(self.panel, self.zoom),
                cx.global::<Preferences>(),
            )
        })
    }

    pub fn shortcut(&self, key: &Keystroke, w: &Window, cx: &App) -> Option<A> {
        let prefs = cx.global::<Preferences>();
        let value = chord(key);
        let committing =
            self.panel == Panel::Commit && self.vcs.message.focus_handle(cx).is_focused(w);

        let context = ShortcutContext {
            sessions: sessions_visible(self.panel, self.zoom),
            committing,
            query: self.page == Page::DataSource
                && matches!(self.zoom, None | Some(Area::Workspace))
                && self.console.running.is_none()
                && self.console.sql.focus_handle(cx).is_focused(w)
                && matches!(self.console.view, crate::app::DataView::Console),
            database: self.console.visible,
            review: self.page == Page::Review,
        };
        let action = context.resolve(&value, prefs).or_else(|| {
            // A global binding set in another project still owns its key,
            // even when its command is inactive in this context.
            let (id, _) = self.settings.run_keys.iter().find(|(_, k)| **k == value)?;
            self.configuration(id)?;
            prefs.check_key(None, &value).ok()?;
            Some(A::Run(RunAction::Launch(id.clone())))
        })?;
        if action == A::Editor(EditorAction::Close)
            && self.shells.visible
            && self.shells.focus.contains_focused(w, cx)
        {
            return Some(A::Terminal(ShellAction::Toggle));
        }
        Some(action)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_follows_the_visible_sidebar() {
        let prefs = Preferences::default();
        let file = A::Pick(Picker::NewFile);
        let chat = A::Sessions(SessionAction::NewDefault);
        for (panel, zoom, expected) in [
            (Panel::Files, None, &file),
            (Panel::Agents, None, &chat),
            (Panel::Agents, Some(Area::Sidebar), &chat),
            (Panel::Agents, Some(Area::Workspace), &file),
            (Panel::Hidden, None, &file),
            (Panel::Commit, None, &file),
        ] {
            let context = ShortcutContext {
                sessions: sessions_visible(panel, zoom),
                ..Default::default()
            };
            assert!(context.resolve("cmd-n", &prefs).as_ref() == Some(expected));
            assert!(context.resolve("alt-shift-enter", &prefs) == Some(A::Pick(Picker::Agents)));
        }
    }

    #[test]
    fn custom_creation_keys_can_be_shared_or_independent() {
        let mut prefs = Preferences::default();
        let binding = |id: &str| SHORTCUTS.iter().find(|s| s.id == id).unwrap();
        let file = binding("new_file");
        let chat = binding("new_session");
        let files = ShortcutContext::default();
        let sessions = ShortcutContext {
            sessions: true,
            ..Default::default()
        };
        prefs.assign(chat, "cmd-j".into()).unwrap();
        assert!(files.resolve("cmd-j", &prefs).as_ref() == Some(&chat.action));
        assert!(sessions.resolve("cmd-n", &prefs).as_ref() == Some(&file.action));
        prefs.assign(file, "cmd-j".into()).unwrap();
        assert!(files.resolve("cmd-j", &prefs).as_ref() == Some(&file.action));
        assert!(sessions.resolve("cmd-j", &prefs).as_ref() == Some(&chat.action));
        assert!(prefs.assign(binding("save"), "cmd-j".into()).is_err());
    }

    #[test]
    fn commit_field_takes_precedence_over_sql() {
        let mut context = ShortcutContext {
            committing: true,
            query: true,
            database: true,
            ..Default::default()
        };
        let commit = A::Git(GitAction::Commit(false));
        let query = A::Sql(DatabaseAction::Query);
        assert!(context.accepts(&commit));
        assert!(!context.accepts(&query));
        context.committing = false;
        assert!(context.accepts(&query));
        assert!(!context.accepts(&commit));
        assert!(!context.accepts(&A::Git(GitAction::Expand)));
    }
}
