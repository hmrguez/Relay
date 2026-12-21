use super::*;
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
    pub preferences_dir: PathBuf,
    pub color: ui::appearance::ColorEditor,
    pub draft: Preferences,
    pub run_keys: HashMap<String, String>,
    pub section: Section,
    pub recording: Option<usize>,
    pub message: String,
    pub index: Field,
    pub index_scroll: ScrollHandle,
    pub page_scroll: ScrollHandle,
    pub page_targets: Vec<TabTarget>,
    pub color_scroll: ScrollHandle,
    pub key_scroll: UniformListScrollHandle,
    pub bindings: std::cell::OnceCell<Bindings>,
    pub discard_focus: FocusHandle,
    pub search: Field,
    pub focus: FocusHandle,
    pub open: bool,
    pub close_focus: FocusHandle,
    pub key_targets: Vec<std::cell::OnceCell<FocusHandle>>,
    pub color_targets: Vec<TabTarget>,
    pub index_targets: Vec<TabTarget>,
}
impl Options {
    pub fn new(w: &mut Window, cx: &mut Cx) -> Self {
        let search = cx.new(|cx| InputState::new(w, cx).placeholder("Search shortcuts…"));
        let index = cx.new(|cx| InputState::new(w, cx).placeholder("Search settings…"));
        cx.subscribe(&index, |v, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                v.options.index_scroll.scroll_to_item(0);
            }
            cx.notify()
        })
        .detach();
        cx.subscribe(&search, |v, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                v.options.bindings.take();
                v.options.key_scroll.scroll_to_item(0, ScrollStrategy::Top);
            }
            cx.notify()
        })
        .detach();
        Self {
            preferences_dir: utils::config(),
            color: ui::appearance::ColorEditor::new(w, cx),
            draft: cx.global::<Preferences>().clone(),
            run_keys: HashMap::new(),
            section: Section::General,
            recording: None,
            message: String::new(),
            index,
            index_scroll: ScrollHandle::new(),
            page_scroll: ScrollHandle::new(),
            page_targets: (0..SETTINGS.len() * 3)
                .map(|_| TabTarget::new(cx))
                .collect(),
            color_scroll: ScrollHandle::new(),
            key_scroll: Default::default(),
            bindings: Default::default(),
            discard_focus: cx.focus_handle().tab_stop(true),
            search,
            focus: cx.focus_handle(),
            open: false,
            close_focus: cx.focus_handle().tab_stop(true),
            key_targets: Vec::new(),
            color_targets: palette::ALL.iter().map(|_| TabTarget::new(cx)).collect(),
            index_targets: (0..ui::options::search_index_len())
                .map(|_| TabTarget::new(cx))
                .collect(),
        }
    }
    fn tab(&self, reverse: bool, w: &mut Window, cx: &App) {
        if self.section == Section::Keys && self.tab_binding(reverse, w, cx) {
            return;
        }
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
        for (targets, scroll) in [
            (&self.index_targets, &self.index_scroll),
            (&self.page_targets, &self.page_scroll),
            (&self.color_targets, &self.color_scroll),
        ] {
            if let Some(target) = targets.iter().find(|t| t.focus.is_focused(w)) {
                target.reveal(scroll);

                break;
            }
        }
    }
}
impl Ide {
    pub fn options_open(&mut self, w: &mut Window, cx: &mut Cx) {
        self.shells.scripts = project::scripts(&self.root);
        let count = SHORTCUTS.len() + self.configurations().count();
        self.options
            .key_targets
            .resize_with(count * 2, Default::default);
        self.options.bindings.take();
        self.options.key_scroll = Default::default();
        self.options.run_keys = self.settings.run_keys.clone();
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

            if self.options.draft != *cx.global::<Preferences>()
                && let Err(e) = self.options.draft.save(&self.options.preferences_dir)
            {
                self.options.message = e.to_string();
                cx.notify();
                return;
            }
            let previous = cx.global::<Preferences>().clone();
            cx.set_global(self.options.draft.clone());
            self.apply_behavior(previous.behavior, w, cx);
            if self.settings.run_keys != self.options.run_keys {
                self.settings.run_keys = self.options.run_keys.clone();
                self.persist();
            }
            for &(_, name) in language::SERVERS {
                if previous.disabled_servers.contains(name)
                    != self.options.draft.disabled_servers.contains(name)
                {
                    self.refresh_server(name, cx);
                }
            }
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
                "backspace" | "delete" => self.set_key(i, String::new()),
                _ => self.set_key(i, chord(key)),
            }
        } else if key.key == "tab"
            && !key.modifiers.platform
            && !key.modifiers.control
            && !key.modifiers.alt
        {
            self.options.tab(key.modifiers.shift, w, cx)
        } else if key.key == "escape" || chord(key) == "cmd-w" {
            self.options_close(false, w, cx)
        } else if chord(key) == "enter" && self.options.index.focus_handle(cx).is_focused(w) {
            // Suppress newline input. The sidebar chooses a result on key-up.
        } else if chord(key) == "cmd-f" {
            w.focus(&self.options.index.focus_handle(cx));
        } else if chord(key) == "cmd-enter" {
            self.options_close(true, w, cx)
        } else {
            return;
        }
        cx.notify();
        cx.stop_propagation();
        w.prevent_default();
    }
}
