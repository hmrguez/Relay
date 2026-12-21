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
        w.focus(&self.options.key_targets[2 * i].focus);
    }

    pub fn set_key(&mut self, i: usize, value: String) {
        let result = self.assign_key(i, value);
        let o = &mut self.options;
        match result {
            Ok(()) => {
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
