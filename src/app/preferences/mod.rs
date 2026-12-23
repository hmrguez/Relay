use super::*;
use actions::{SHORTCUTS, Shortcut, chord};
mod apply;
mod catalog;
mod options;
mod section;
mod setting;
mod shortcuts;
pub use catalog::{Behavior, SETTINGS, Section, Setting};
pub use options::Options;
use serde::{Deserialize, Serialize};

#[derive(Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CodeFont {
    #[default]
    JetBrainsMono,
    Menlo,
    Monaco,
}
impl CodeFont {
    pub const ALL: [Self; 3] = [Self::JetBrainsMono, Self::Menlo, Self::Monaco];
    pub fn family(self) -> &'static str {
        match self {
            Self::JetBrainsMono => "JetBrains Mono",
            Self::Menlo => "Menlo",
            Self::Monaco => "Monaco",
        }
    }
}

#[derive(Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub behavior: Behavior,
    pub only_agent: Option<Agent>,
    pub palette: palette::Palette,
    pub font: CodeFont,
    bindings: HashMap<String, String>,
    pub disable_double_shift: bool,
    pub reduce_motion: bool,
    pub open_shell: bool,
    pub disabled_servers: HashSet<String>,
}
impl Global for Preferences {}

impl Preferences {
    pub fn default_agent(&self, last: Agent) -> Agent {
        self.only_agent.unwrap_or(last)
    }
    pub fn agent_enabled(&self, agent: Agent) -> bool {
        self.only_agent.is_none_or(|only| only == agent)
    }
    pub fn apply(&self, cx: &mut App) {
        self.palette.apply(self.font.family(), cx);
    }
    pub fn load() -> Self {
        let mut prefs: Self = fs::read(utils::config().join("preferences.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        prefs.keep_custom_bindings();
        prefs
    }
    // A previous release allowed a custom command to take a now-default key.
    // Prefer the user's binding over silently replacing it on upgrade.
    fn keep_custom_bindings(&mut self) {
        for s in SHORTCUTS {
            if !s.default.is_empty()
                && !self.bindings.contains_key(s.id)
                && self
                    .bindings
                    .iter()
                    .any(|(id, key)| key == s.default && !s.can_share_with(id))
            {
                self.bindings.insert(s.id.into(), String::new());
            }
        }
    }
    fn save(&self, dir: &Path) -> anyhow::Result<()> {
        fs::create_dir_all(dir)?;
        let tmp = dir.join(format!("preferences-{}.tmp", uuid::Uuid::new_v4()));
        fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(tmp, dir.join("preferences.json"))?;
        Ok(())
    }
    pub fn key(&self, s: &Shortcut) -> &str {
        self.bindings
            .get(s.id)
            .map(String::as_str)
            .unwrap_or(s.default)
    }
    pub fn toggle_server(&mut self, name: &str) {
        if !self.disabled_servers.remove(name) {
            self.disabled_servers.insert(name.to_owned());
        }
    }
    pub fn reset_keys(&mut self) {
        self.bindings.clear()
    }
    pub fn check_key(&self, target: Option<&Shortcut>, value: &str) -> Result<(), String> {
        if !value.is_empty() {
            let Ok(key) = Keystroke::parse(value) else {
                return Err("Unsupported key".into());
            };
            let m = key.modifiers;
            let function = key
                .key
                .strip_prefix('f')
                .and_then(|n| n.parse::<u8>().ok())
                .is_some_and(|n| (1..=24).contains(&n));
            if !(m.platform || m.control || m.alt || function) {
                return Err("Use ⌘, ⌥, ⌃ or a function key.".into());
            }
            if matches!(
                value,
                "cmd-c" | "cmd-x" | "cmd-v" | "cmd-a" | "cmd-z" | "cmd-shift-z"
            ) {
                return Err("Reserved for text editing".into());
            }
            if let Some(other) = SHORTCUTS.iter().find(|other| {
                self.key(other) == value
                    && target.is_none_or(|s| other.id != s.id && !s.can_share_with(other.id))
            }) {
                return Err(format!("Already assigned to {}", other.name));
            }
        }
        Ok(())
    }
    pub fn assign(&mut self, s: &Shortcut, value: String) -> Result<(), String> {
        self.check_key(Some(s), &value)?;
        if value == s.default {
            self.bindings.remove(s.id);
        } else {
            self.bindings.insert(s.id.into(), value);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Preferences, SHORTCUTS, chord};
    use crate::app::actions::display;
    use gpui::Keystroke;
    #[test]
    fn language_servers_are_opt_out_and_saved_independently() {
        use crate::language::{SERVERS, for_path};
        use std::path::Path;
        let mut prefs: Preferences = serde_json::from_str("{}").unwrap();
        assert!(prefs.disabled_servers.is_empty());
        for path in ["x.ts", "x.js", "x.rs", "x.py", "X.java"] {
            let name = for_path(Path::new(path)).server_name().unwrap();
            assert!(SERVERS.iter().any(|&(_, id)| id == name));
            prefs.toggle_server(name);
            let mut saved: Preferences =
                serde_json::from_str(&serde_json::to_string(&prefs).unwrap()).unwrap();
            assert_eq!(saved.disabled_servers.len(), 1);
            assert!(saved.disabled_servers.contains(name));
            saved.toggle_server(name);
            assert!(saved.disabled_servers.is_empty());
            prefs = saved;
        }
    }

    #[test]
    fn code_font_is_backwards_compatible() {
        let old: Preferences = serde_json::from_str("{}").unwrap();
        assert_eq!(old.font.family(), "JetBrains Mono");
        for font in super::CodeFont::ALL {
            let prefs = Preferences {
                font,
                ..Default::default()
            };
            let saved = serde_json::to_string(&prefs).unwrap();
            assert!(serde_json::from_str::<Preferences>(&saved).unwrap().font == font);
        }
    }
    #[test]
    fn toolbar_order_and_upgrade_conflicts() {
        let mut prefs = Preferences::default();
        for (i, id) in [
            "sessions", "files", "commit", "review", "split", "log", "terminal", "database",
        ]
        .iter()
        .enumerate()
        {
            assert_eq!(SHORTCUTS[i].id, *id);
            assert_eq!(prefs.key(&SHORTCUTS[i]), format!("cmd-{}", i + 1));
        }
        prefs.bindings.insert("actions".into(), "cmd-4".into());
        prefs.keep_custom_bindings();
        assert_eq!(prefs.key(&SHORTCUTS[3]), "");
        assert_eq!(prefs.bindings["actions"], "cmd-4");
    }
    #[test]
    fn existing_custom_shortcut_takes_priority_over_both_creation_defaults() {
        let mut prefs = Preferences::default();
        prefs.bindings.insert("actions".into(), "cmd-n".into());
        prefs.keep_custom_bindings();
        assert_eq!(prefs.bindings["actions"], "cmd-n");
        assert_eq!(prefs.bindings["new_file"], "");
        assert_eq!(prefs.bindings["new_session"], "");
    }
    #[test]
    fn defaults_are_recordable() {
        let mut prefs = Preferences::default();
        for s in SHORTCUTS.iter().filter(|s| !s.default.is_empty()) {
            assert_eq!(chord(&Keystroke::parse(s.default).unwrap()), s.default);
            assert!(!display(s.default).is_empty());
            prefs.assign(s, s.default.into()).unwrap()
        }
    }
    #[test]
    fn remap_checks_conflicts_and_persists_unbound() {
        let s = &SHORTCUTS[0];
        let mut prefs = Preferences::default();
        assert!(prefs.assign(s, "cmd-s".into()).is_err());
        assert!(prefs.assign(s, "a".into()).is_err());
        prefs.assign(s, "cmd-j".into()).unwrap();
        assert_eq!(prefs.key(s), "cmd-j");
        prefs.assign(s, String::new()).unwrap();
        let saved: Preferences =
            serde_json::from_str(&serde_json::to_string(&prefs).unwrap()).unwrap();
        assert_eq!(saved.key(s), "");
    }
}
