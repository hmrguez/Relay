use super::*;
impl Ide {
    pub(crate) fn keys(&mut self, key: &Keystroke, w: &mut Window, cx: &mut Cx) {
        self.last_shift = None;
        if self.dialog.is_some() {
            return self.dialog_key(key, w, cx);
        }
        if self.docs.key(key, cx) {
            cx.stop_propagation();
            w.prevent_default();
            return;
        }
        if self.options.open {
            return self.options_key(key, w, cx);
        }
        let k = key.key.as_str();
        let m = key.modifiers;
        if self.branch_key(key, w, cx) {
            cx.notify();
        } else if let Some(form) = &self.data.form {
            match k {
                "escape" => self.act(IdeCommand::Data(SourceAction::Cancel), w, cx),
                "enter"
                    if m.platform
                        || form.fields.iter().any(|f| f.focus_handle(cx).is_focused(w)) =>
                {
                    self.act(IdeCommand::Data(SourceAction::Save(false)), w, cx)
                }
                "tab" => {
                    if m.shift {
                        w.focus_prev()
                    } else {
                        w.focus_next()
                    }
                    if !form.focus.contains_focused(w, cx) {
                        if m.shift {
                            w.focus(&form.save);
                        } else {
                            w.focus(&form.close)
                        }
                    }
                }
                _ => return,
            }
        } else if self.vcs.menu.is_some() {
            let items = self.vcs.menu_items();
            match k {
                "down" => self.vcs.menu_index = (self.vcs.menu_index + 1) % items.len(),
                "up" => self.vcs.menu_index = (self.vcs.menu_index + items.len() - 1) % items.len(),
                "enter" => self.act(items[self.vcs.menu_index].1.clone(), w, cx),
                _ => self.vcs.menu = None,
            }
            cx.notify()
        } else if self.picker.is_none()
            && let Some(a) = self.shortcut(key, w, cx)
        {
            self.act(a, w, cx)
        } else if k == "tab"
            && self.picker.is_none()
            && self.panel == Panel::Commit
            && self.vcs.message.focus_handle(cx).is_focused(w)
        {
            if m.shift {
                w.focus_prev()
            } else {
                w.focus_next()
            }
        } else if k == "tab"
            && self.picker.is_none()
            && let Some(t) = self
                .shells
                .iter()
                .chain(self.chats.iter().filter_map(|c| c.terminal.as_ref()))
                .find(|t| t.read(cx).focus.is_focused(w))
        {
            t.read(cx).send_tab(m.shift)
        } else if self.picker.is_none()
            && self.page == Page::Review
            && self.workspace_focus.is_focused(w)
            && !m.modified()
            && matches!(
                k,
                "up" | "down" | "left" | "right" | "pageup" | "pagedown" | "home" | "end"
            )
        {
            self.vcs.pan_review(k);
            cx.notify()
        } else if self.vcs.visible
            && !self.vcs.console
            && self.vcs.log_focus.is_focused(w)
            && matches!(k, "up" | "down" | "enter")
            && !m.platform
        {
            let indices = self.vcs.matching(cx);
            let current = indices.iter().position(|i| Some(*i) == self.vcs.selected);
            if k == "enter" {
                if let (Some(row), Some(c)) = (self.vcs.current(), self.vcs.files.first()) {
                    GitAction::Diff(c.path.clone(), Some(row.hash.clone())).perform(self, w, cx)
                }
            } else {
                let p = current.map_or(0, |i| {
                    if k == "up" {
                        i.saturating_sub(1)
                    } else {
                        (i + 1).min(indices.len() - 1)
                    }
                });
                if let Some(i) = indices.get(p) {
                    self.vcs.log_scroll.scroll_to_item(p);
                    GitAction::Select(*i).perform(self, w, cx)
                }
            }
            cx.notify()
        } else if self.picker.is_none()
            && self.tree_focus.is_focused(w)
            && !m.platform
            && !m.control
            && !m.alt
            && !self.tree.is_empty()
        {
            self.tree_index = self.tree_index.min(self.tree.len() - 1);
            let (path, _, dir) = self.tree[self.tree_index].clone();
            match k {
                "escape" => self.focus_page(w, cx),
                "down" => self.tree_index = (self.tree_index + 1).min(self.tree.len() - 1),
                "up" => self.tree_index = self.tree_index.saturating_sub(1),
                "enter" if !dir => self.open(path, None, w, cx),
                "right" if dir && self.dirs.contains(&path) => {
                    if self
                        .tree
                        .get(self.tree_index + 1)
                        .is_some_and(|(child, _, _)| child.parent() == Some(&path))
                    {
                        self.tree_index += 1
                    }
                }
                "left" if !self.dirs.contains(&path) => {
                    if let Some(i) = self
                        .tree
                        .iter()
                        .position(|(p, _, _)| path.parent() == Some(p))
                    {
                        self.tree_index = i
                    }
                }
                "enter" | "left" | "right" if dir => self.act(IdeCommand::Toggle(path), w, cx),
                _ => return,
            }
            self.tree_scroll.scroll_to_item(self.tree_index);
            cx.notify()
        } else if self.picker.is_some() && !m.platform {
            match k {
                "escape" => {
                    self.picker = None;
                    self.focus_page(w, cx)
                }
                "tab" if m.shift => self.selected = self.selected.saturating_sub(1),
                "down" | "tab" => {
                    self.selected =
                        (self.selected + 1).min(self.choices(cx).len().saturating_sub(1))
                }
                "up" => self.selected = self.selected.saturating_sub(1),
                "enter" => self.confirm(w, cx),
                _ => return,
            }
            self.results_scroll.scroll_to_item(self.selected);
            cx.notify()
        } else {
            if k == "escape" && self.page == Page::Review && self.workspace_focus.is_focused(w) {
                self.act(IdeCommand::Back, w, cx)
            } else if self.picker.is_some()
                && let Some(a) = self.shortcut(key, w, cx)
            {
                self.act(a, w, cx)
            } else if chord(key) != "cmd-f" {
                return;
            }
        }
        cx.stop_propagation();
        w.prevent_default()
    }
}
