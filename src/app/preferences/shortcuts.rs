use super::*;

impl Ide {
    pub fn record_run_key(&mut self, id: &str, w: &mut Window, cx: &mut Cx) {
        self.options_open(w, cx);
        self.options.section = Section::Keys;
        let target = self
            .configurations()
            .enumerate()
            .find(|(_, c)| c.id == id)
            .map(|(index, c)| (SHORTCUTS.len() + index, c.name.clone()));
        let Some((i, name)) = target else {
            self.options.message = "Configuration unavailable.".into();
            return;
        };
        self.options
            .search
            .update(cx, |f, cx| f.set_value(format!(r#""{name}""#), w, cx));
        self.options.recording = Some(i);
        w.focus(self.options.key_focus(2 * i, cx));
    }

    pub fn set_key(&mut self, i: usize, value: String) {
        let result = self.assign_key(i, value);
        let o = &mut self.options;
        match result {
            Ok(()) => {
                o.bindings.take();
                o.recording = None;
                o.message.clear()
            }
            Err(msg) => o.message = msg,
        }
    }
    fn assign_key(&mut self, i: usize, value: String) -> Result<(), String> {
        let target = SHORTCUTS.get(i);
        let run = i
            .checked_sub(SHORTCUTS.len())
            .and_then(|index| self.configurations().nth(index))
            .map(|c| c.id.clone());
        if !value.is_empty()
            && let Some(other) = self.configurations().find(|c| {
                Some(&c.id) != run.as_ref() && self.options.run_keys.get(&c.id) == Some(&value)
            })
        {
            return Err(format!("Already assigned to {}", other.name));
        }
        let o = &mut self.options;
        if let Some(s) = target {
            o.draft.assign(s, value)?;
        } else if let Some(id) = run {
            o.draft.check_key(None, &value)?;
            if value.is_empty() {
                o.run_keys.remove(&id);
            } else {
                // Reclaim the key if a package script has disappeared.
                o.run_keys.retain(|_, key| key != &value);
                o.run_keys.insert(id, value);
            }
        }
        Ok(())
    }
}

pub(in crate::app) enum BindingRow {
    Header(&'static str),
    Command(usize),
}

#[derive(Default)]
pub(in crate::app) struct Bindings {
    pub rows: Vec<BindingRow>,
    // Tab order includes unmounted controls, with Restore before Record.
    stops: Vec<(usize, usize)>,
}

impl Options {
    pub fn key_focus(&self, index: usize, cx: &App) -> &FocusHandle {
        self.key_targets[index].get_or_init(|| cx.focus_handle().tab_stop(true))
    }

    pub(super) fn tab_binding(&self, reverse: bool, w: &mut Window, cx: &App) -> bool {
        let Some(list) = self.bindings.get() else {
            return false;
        };
        let search = self.search.focus_handle(cx);
        let stops = &list.stops;
        let next = if !reverse && search.is_focused(w) {
            stops.first()
        } else if reverse && self.discard_focus.is_focused(w) {
            stops.last()
        } else if let Some(at) = stops.iter().position(|&(i, _)| {
            self.key_targets[i]
                .get()
                .is_some_and(|handle| handle.is_focused(w))
        }) {
            if reverse {
                at.checked_sub(1).and_then(|i| stops.get(i))
            } else {
                stops.get(at + 1)
            }
        } else {
            return false;
        };
        if let Some(&(i, pos)) = next {
            self.key_scroll.scroll_to_item(
                if pos == 1 { 0 } else { pos },
                if reverse {
                    ScrollStrategy::Top
                } else {
                    ScrollStrategy::Bottom
                },
            );
            w.focus(self.key_focus(i, cx));
        } else {
            w.focus(if reverse {
                &search
            } else {
                &self.discard_focus
            });
        }
        true
    }
}

impl Ide {
    pub(in crate::app) fn binding(&self, i: usize) -> (&'static str, &str, &'static str, &str) {
        let o = &self.options;
        if let Some(s) = SHORTCUTS.get(i) {
            return (s.group, s.name, s.default, o.draft.key(s));
        }
        let c = self.configurations().nth(i - SHORTCUTS.len()).unwrap();
        let group = if c.script() {
            "Run package scripts · This project"
        } else {
            "Run configurations · This project"
        };
        (
            group,
            &c.name,
            "",
            o.run_keys.get(&c.id).map_or("", String::as_str),
        )
    }

    pub(in crate::app) fn bindings(&self, cx: &App) -> &Bindings {
        self.options.bindings.get_or_init(|| {
            let q = self.options.search.read(cx).value().trim().to_lowercase();
            let exact = q.strip_prefix('"').and_then(|s| s.strip_suffix('"'));
            let mut list = Bindings::default();
            let mut last = "";
            for i in 0..SHORTCUTS.len() + self.configurations().count() {
                let (section, label, default, value) = self.binding(i);
                let matches = match exact {
                    Some(target) => label.to_lowercase() == target,
                    None => {
                        q.is_empty()
                            || format!("{label} {section} {} {value}", actions::display(value))
                                .to_lowercase()
                                .contains(&q)
                    }
                };
                if !matches {
                    continue;
                }
                if last != section {
                    last = section;
                    list.rows.push(BindingRow::Header(section));
                }
                let pos = list.rows.len();
                if value != default {
                    list.stops.push((2 * i + 1, pos));
                }
                list.stops.push((2 * i, pos));
                list.rows.push(BindingRow::Command(i));
            }
            list
        })
    }
}
