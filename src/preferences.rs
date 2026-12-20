use super::*;
use CommandId as A;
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

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub palette: palette::Palette,
    pub font: CodeFont,
    bindings: HashMap<String, String>,
    pub disable_double_shift: bool,
    pub reduce_motion: bool,
    pub open_shell: bool,
}
impl Global for Preferences {}

pub struct Shortcut {
    pub id: &'static str,
    pub name: &'static str,
    pub group: &'static str,
    pub action: A,
    pub default: &'static str,
}

macro_rules! shortcuts {
    ($($group:literal => [$($id:ident: $name:literal,$action:expr,$key:literal;)*])*) => {
        pub const SHORTCUTS:&[Shortcut]=&[$($(Shortcut{id:stringify!($id),name:$name,group:$group,action:$action,default:$key},)*)*];
    }
}
shortcuts! {
    "Toolbar" => [
        sessions:"Agent sessions",A::Panel(Panel::Agents),"cmd-1";
        files:"Project tree",A::Panel(Panel::Files),"cmd-2";
        commit:"Commit panel",A::Panel(Panel::Commit),"cmd-3";
        review:"Review changes",A::Review,"cmd-4";
        split:"Split editor and session",A::Split,"cmd-5";
        log:"Git log",A::Git(G::Toggle),"cmd-6";
        terminal:"Terminal",A::Shell,"cmd-7";
        database:"Database",A::Db,"cmd-8";
    ]
    "Workspace" => [
        actions:"Find action", A::Pick(Picker::Actions),"cmd-shift-a";
        preferences:"Settings",A::Preferences,"cmd-,";
        maximize:"Maximize or restore focused pane",A::Maximize,"cmd-shift-m";
        cycle:"Focus next pane",A::CycleFocus(false),"f6";
        reverse_cycle:"Focus previous pane",A::CycleFocus(true),"shift-f6";
        project:"Open project",A::Project,"cmd-o";
        terminal_alt:"Terminal (alternate)",A::Shell,"alt-f12";
        shell:"Terminal (backtick)",A::Shell,"cmd-`";
        new_terminal:"New terminal",A::NewShell,"";
        refresh:"Refresh project",A::Refresh,"";
        quit:"Quit Relay",A::Quit,"cmd-q";
    ]
    "Prompting and review" => [
        choose:"New session",A::Pick(Picker::Agents),"alt-shift-enter";
        codex:"New Codex session",A::New(Agent::Codex),"";
        claude:"New Claude session",A::New(Agent::Claude),"";
        search_sessions:"Search sessions",A::Pick(Picker::Sessions),"";
        attach:"Attach current file",A::Attach,"";
        split_alt:"Split editor and session (alternate)",A::Split,"cmd-\\";
        review_alt:"Review changes (alternate)",A::Review,"cmd-shift-r";
        previous:"Previous difference",A::Git(G::Next(false)),"";
        next:"Next difference",A::Git(G::Next(true)),"";
        expand:"Toggle unchanged lines",A::Git(G::Expand),"";
    ]
    "Editor and navigation" => [
        open:"Go to file",A::Pick(Picker::Files),"cmd-shift-o";
        open_alt:"Go to file (alternate)",A::Pick(Picker::Files),"cmd-p";
        recent:"Recent files",A::Pick(Picker::Recent),"cmd-e";
        find:"Find in editor",A::Find,"cmd-f";
        search:"Find in files",A::Pick(Picker::Text),"cmd-shift-f";
        line:"Go to line",A::Pick(Picker::Line),"cmd-l";
        docs:"Show documentation",A::Documentation,"cmd-i";
        definition:"Go to definition",A::Definition,"cmd-b";
        usages:"Find usages",A::FindUsages,"alt-f7";
        reveal:"Select opened file",A::Reveal,"";
        back:"Back",A::Back,"alt-cmd-left";
        forward:"Forward",A::Forward,"alt-cmd-right";
        back_alt:"Back (alternate)",A::Back,"cmd-[";
        forward_alt:"Forward (alternate)",A::Forward,"cmd-]";
        new_file:"New file",A::Pick(Picker::NewFile),"cmd-n";
        save:"Save all",A::Save,"cmd-s";
        close:"Close editor",A::Close,"cmd-w";
    ]
    "Git" => [
        commit_alt:"Commit panel (alternate)",A::Panel(Panel::Commit),"cmd-k";
        commit_message:"Commit from message field",A::Git(G::Commit(false)),"cmd-enter";
        log_alt:"Git log (alternate)",A::Git(G::Toggle),"cmd-9";
        menu:"Git actions",A::Git(G::Menu(None)),"ctrl-.";
        branches:"Git branches",A::Pick(Picker::Branches),"";
        push:"Push…",A::Git(G::Run(git::Operation::Push)),"cmd-shift-k";
        pull:"Pull…",A::Git(G::Run(git::Operation::Pull)),"";
        fetch:"Fetch",A::Git(G::Execute(git::Operation::Fetch)),"";
    ]
    "Data" => [
        source:"Add data source",A::Pick(Picker::Sources),"ctrl-enter";
        connect:"Connect SQLite",A::Connect,"";
        create:"Create SQLite database",A::CreateDatabase,"";
        query:"Run SQL query",A::Query,"cmd-enter";
    ]
}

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
impl Preferences {
    pub fn apply(&self, cx: &mut App) {
        self.palette.apply(self.font.family(), cx);
    }
    pub fn load() -> Self {
        let mut prefs: Self = fs::read(project::config().join("preferences.json"))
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
                && self.bindings.values().any(|key| key == s.default)
                && !matches!(s.id, "query" | "commit_message")
            {
                self.bindings.insert(s.id.into(), String::new());
            }
        }
    }
    fn save(&self) -> anyhow::Result<()> {
        let dir = project::config();
        fs::create_dir_all(&dir)?;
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
    pub fn reset_keys(&mut self) {
        self.bindings.clear()
    }
    pub fn assign(&mut self, s: &Shortcut, value: String) -> Result<(), String> {
        if !value.is_empty() {
            let Ok(key) = Keystroke::parse(&value) else {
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
                value.as_str(),
                "cmd-c" | "cmd-x" | "cmd-v" | "cmd-a" | "cmd-z" | "cmd-shift-z"
            ) {
                return Err("Reserved for text editing".into());
            }
            if let Some(other) = SHORTCUTS.iter().find(|other| {
                other.id != s.id
                    && self.key(other) == value
                    && !matches!(
                        (s.id, other.id),
                        ("query", "commit_message") | ("commit_message", "query")
                    )
            }) {
                return Err(format!("Already assigned to {}", other.name));
            }
        }
        if value == s.default {
            self.bindings.remove(s.id);
        } else {
            self.bindings.insert(s.id.into(), value);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Section {
    General,
    Appearance,
    Keys,
}

// Scrollable settings rows can live inside groups, several levels below
// the scroller. Remember their painted position for minimal Tab scrolling.
pub struct TabTarget {
    pub focus: FocusHandle,
    bounds: Rc<std::cell::Cell<Bounds<Pixels>>>,
}
impl TabTarget {
    fn new(cx: &App) -> Self {
        Self {
            focus: cx.focus_handle().tab_stop(true),
            bounds: Default::default(),
        }
    }
    pub fn track(&self, d: Stateful<Div>) -> Stateful<Div> {
        let bounds = self.bounds.clone();
        d.relative().track_focus(&self.focus).child(
            canvas(move |b, _, _| bounds.set(b), |_, _, _, _| {})
                .absolute()
                .inset_0(),
        )
    }
    fn reveal(&self, scroll: &ScrollHandle) {
        let row = self.bounds.get();
        let view = scroll.bounds();
        let dy = (view.top() + px(5.) - row.top()).max(px(0.))
            + (view.bottom() - px(5.) - row.bottom()).min(px(0.));
        if dy != px(0.) {
            scroll.set_offset(scroll.offset() + point(px(0.), dy));
        }
    }
}

pub struct Options {
    pub color: ui::appearance::ColorEditor,
    pub draft: Preferences,
    pub section: Section,
    pub recording: Option<usize>,
    pub message: String,
    pub index: Field,
    pub index_scroll: ScrollHandle,
    pub color_scroll: ScrollHandle,
    pub key_scroll: ScrollHandle,
    pub appearance_scroll: ScrollHandle,
    pub search: Field,
    pub focus: FocusHandle,
    pub open: bool,
    pub close_focus: FocusHandle,
    pub key_targets: Vec<TabTarget>,
    pub color_targets: Vec<TabTarget>,
    pub index_targets: Vec<TabTarget>,
}
impl Options {
    pub fn new(w: &mut Window, cx: &mut Cx) -> Self {
        let search = cx.new(|cx| InputState::new(w, cx).placeholder("Search shortcuts…"));
        let index = cx.new(|cx| InputState::new(w, cx).placeholder("Search…"));
        cx.subscribe(&index, |v, _, _: &InputEvent, cx| {
            v.options.index_scroll.scroll_to_item(0);
            cx.notify()
        })
        .detach();
        cx.subscribe(&search, |v, _, _: &InputEvent, cx| {
            v.options.key_scroll.scroll_to_item(0);
            cx.notify()
        })
        .detach();
        Self {
            color: ui::appearance::ColorEditor::new(w, cx),
            draft: cx.global::<Preferences>().clone(),
            section: Section::General,
            recording: None,
            message: String::new(),
            index,
            index_scroll: ScrollHandle::new(),
            color_scroll: ScrollHandle::new(),
            key_scroll: ScrollHandle::new(),
            appearance_scroll: ScrollHandle::new(),
            search,
            focus: cx.focus_handle(),
            open: false,
            close_focus: cx.focus_handle().tab_stop(true),
            key_targets: (0..SHORTCUTS.len() * 2)
                .map(|_| TabTarget::new(cx))
                .collect(),
            color_targets: palette::ALL.iter().map(|_| TabTarget::new(cx)).collect(),
            index_targets: (0..ui::options::search_index_len())
                .map(|_| TabTarget::new(cx))
                .collect(),
        }
    }
    fn tab(&self, reverse: bool, w: &mut Window, cx: &App) {
        let first = self.index.focus_handle(cx);
        if reverse && (first.is_focused(w) || self.focus.is_focused(w)) {
            w.focus(&self.close_focus);
        } else if !reverse && (self.close_focus.is_focused(w) || self.focus.is_focused(w)) {
            w.focus(&first);
        } else if reverse {
            w.focus_prev();
        } else {
            w.focus_next();
        }
        if !self.focus.contains_focused(w, cx) {
            w.focus(if reverse { &self.close_focus } else { &first });
        }
        for (targets, scroll, color) in [
            (&self.key_targets, &self.key_scroll, false),
            (&self.index_targets, &self.index_scroll, false),
            (&self.color_targets, &self.color_scroll, true),
        ] {
            if let Some(target) = targets.iter().find(|t| t.focus.is_focused(w)) {
                target.reveal(scroll);
                if color {
                    self.appearance_scroll.scroll_to_bottom()
                }
                break;
            }
        }
    }
    pub fn set_key(&mut self, i: usize, value: String) {
        match self.draft.assign(&SHORTCUTS[i], value) {
            Ok(()) => {
                self.recording = None;
                self.message.clear()
            }
            Err(msg) => self.message = msg,
        }
    }
}
impl Ide {
    pub fn options_open(&mut self, w: &mut Window, cx: &mut Cx) {
        self.options.open = true;
        self.options
            .index
            .update(cx, |v, cx| v.set_value("", w, cx));
        self.options.color.sync(w, cx);
        self.options.draft = cx.global::<Preferences>().clone();
        self.options
            .search
            .update(cx, |v, cx| v.set_value("", w, cx));
        self.options.message.clear();
        self.options.recording = None;
        w.focus(&self.options.focus)
    }
    pub fn options_close(&mut self, save: bool, w: &mut Window, cx: &mut Cx) {
        let changed = self.options.draft.palette != cx.global::<Preferences>().palette;
        if save {
            if !self.options.color.valid(cx) {
                self.options.section = Section::Appearance;
                cx.notify();
                return;
            }

            if let Err(e) = self.options.draft.save() {
                self.options.message = e.to_string();
                cx.notify();
                return;
            }
            cx.set_global(self.options.draft.clone());
            if changed {
                self.refresh_diff_colors(cx)
            }
        } else if changed || self.options.draft.font != cx.global::<Preferences>().font {
            cx.global::<Preferences>().clone().apply(cx);
        }
        self.options.open = false;
        self.focus_page(w, cx);
        cx.notify()
    }
    pub fn options_key(&mut self, key: &Keystroke, w: &mut Window, cx: &mut Cx) {
        if let Some(i) = self.options.recording {
            match key.key.as_str() {
                "escape" => {
                    self.options.recording = None;
                    self.options.message.clear()
                }
                "backspace" | "delete" => self.options.set_key(i, String::new()),
                _ => self.options.set_key(i, chord(key)),
            }
        } else if key.key == "tab"
            && !key.modifiers.platform
            && !key.modifiers.control
            && !key.modifiers.alt
        {
            self.options.tab(key.modifiers.shift, w, cx)
        } else if key.key == "escape" || chord(key) == "cmd-w" {
            self.options_close(false, w, cx)
        } else if chord(key) == "cmd-enter" {
            self.options_close(true, w, cx)
        } else {
            return;
        }
        cx.notify();
        cx.stop_propagation();
        w.prevent_default();
    }
    pub fn shortcut(&self, key: &Keystroke, w: &Window, cx: &App) -> Option<A> {
        let prefs = cx.global::<Preferences>();
        let value = chord(key);
        let committing =
            self.panel == Panel::Commit && self.vcs.message.focus_handle(cx).is_focused(w);
        SHORTCUTS
            .iter()
            .find(|s| {
                prefs.key(s) == value
                    && match s.action {
                        A::Git(G::Commit(false)) => committing,
                        A::Query => {
                            !committing && self.page == Page::DataSource && self.bucket().is_none()
                        }
                        A::Pick(Picker::Sources) => self.show_db,
                        A::Git(G::Expand | G::Next(_)) => self.page == Page::Review,
                        _ => true,
                    }
            })
            .map(|s| s.action.clone())
    }
}
#[cfg(test)]
mod tests {
    use super::{Preferences, SHORTCUTS, chord, display};
    use gpui::Keystroke;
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
