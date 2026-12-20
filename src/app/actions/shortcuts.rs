use super::{DatabaseAction, GitAction, Ide, IdeCommand, Panel, Picker, SHORTCUTS};
use crate::app::{Page, Preferences};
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
    let prefs = cx.global::<Preferences>();
    SHORTCUTS
        .iter()
        .find(|s| &s.action == a && !prefs.key(s).is_empty())
        .map(|s| display(prefs.key(s)))
        .unwrap_or_default()
}
struct ShortcutContext {
    committing: bool,
    query: bool,
    database: bool,
    review: bool,
}

impl ShortcutContext {
    fn accepts(&self, action: &A) -> bool {
        match action {
            A::Git(GitAction::Commit(false)) => self.committing,
            A::Sql(DatabaseAction::Query) => !self.committing && self.query,
            A::Pick(Picker::Sources) => self.database,
            A::Git(GitAction::Expand | GitAction::Next(_)) => self.review,
            _ => true,
        }
    }
}

impl Ide {
    pub fn shortcut(&self, key: &Keystroke, w: &Window, cx: &App) -> Option<A> {
        let prefs = cx.global::<Preferences>();
        let value = chord(key);
        let committing =
            self.panel == Panel::Commit && self.vcs.message.focus_handle(cx).is_focused(w);

        let context = ShortcutContext {
            committing,
            query: self.page == Page::DataSource && self.bucket().is_none(),
            database: self.console.visible,
            review: self.page == Page::Review,
        };
        SHORTCUTS
            .iter()
            .find(|s| prefs.key(s) == value && context.accepts(&s.action))
            .map(|s| s.action.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::{A, DatabaseAction, GitAction, ShortcutContext};
    #[test]
    fn commit_field_takes_precedence_over_sql() {
        let mut context = ShortcutContext {
            committing: true,
            query: true,
            database: true,
            review: false,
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
