use super::{
    Cx, ExplorerAction, GitAction, Ide, IdeAction, IdeCommand, Panel, SourceAction, chord,
};
use crate::app::Page;
use gpui::{Focusable, Keystroke, Window};
impl Ide {
    pub(crate) fn keys(&mut self, key: &Keystroke, w: &mut Window, cx: &mut Cx) {
        self.last_shift = None;
        if self.dialog.is_some() {
            return self.dialog_key(key, w, cx);
        }
        if self.vcs.pulls.editor.is_some() {
            return self.review_popup_key(key, w, cx);
        }
        if self.editor.docs.key(key, cx) {
            cx.stop_propagation();
            w.prevent_default();
            return;
        }
        if self.options.open {
            return self.options_key(key, w, cx);
        }
        let k = key.key.as_str();
        let m = key.modifiers;
        if self.composer_key(key, w, cx) || self.branch_key(key, w, cx) {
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
        } else if self.picker.mode.is_none()
            && let Some(crate::app::editor::Preview::Markdown(doc)) = &self.editor.preview
            && doc.update(cx, |md, cx| md.key(key, w, cx))
        {
            cx.notify();
        } else if self.picker.mode.is_none()
            && let Some(a) = self.shortcut(key, w, cx)
        {
            self.act(a, w, cx)
        } else if self.picker.mode.is_none()
            && (self.group_key(key, w, cx) || self.pull_key(key, w, cx))
        {
            cx.notify()
        } else if k == "tab"
            && self.picker.mode.is_none()
            && self.panel == Panel::Commit
            && self.vcs.message.focus_handle(cx).is_focused(w)
        {
            if m.shift {
                w.focus_prev()
            } else {
                w.focus_next()
            }
        } else if k == "tab"
            && self.picker.mode.is_none()
            && let Some(t) = self
                .shells
                .tabs
                .iter()
                .map(|t| &t.term)
                .chain(
                    self.sessions
                        .chats
                        .iter()
                        .filter_map(|c| c.terminal.as_ref()),
                )
                .find(|t| t.read(cx).focus.is_focused(w))
        {
            t.read(cx).send_tab(m.shift)
        } else if self.picker.mode.is_none()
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
            let current = self
                .vcs
                .selected
                .and_then(|i| indices.binary_search(&i).ok());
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
                    self.vcs
                        .log_scroll
                        .scroll_to_item(p, gpui::ScrollStrategy::Center);
                    GitAction::Select(*i).perform(self, w, cx)
                }
            }
            cx.notify()
        } else if self.picker.mode.is_none()
            && self.files.focus.is_focused(w)
            && !m.platform
            && !m.control
            && !m.alt
            && !self.files.entries.is_empty()
        {
            self.files.index = self.files.index.min(self.files.entries.len() - 1);
            let (path, _, dir) = self.files.entries[self.files.index].clone();
            match k {
                "escape" => self.focus_page(w, cx),
                "down" => {
                    self.files.index = (self.files.index + 1).min(self.files.entries.len() - 1)
                }
                "up" => self.files.index = self.files.index.saturating_sub(1),
                "enter" if !dir => self.open(path, None, w, cx),
                "right" if dir && self.files.dirs.contains(&path) => {
                    if self
                        .files
                        .entries
                        .get(self.files.index + 1)
                        .is_some_and(|(child, _, _)| child.parent() == Some(&path))
                    {
                        self.files.index += 1
                    }
                }
                "left" if !self.files.dirs.contains(&path) => {
                    if let Some(i) = self
                        .files
                        .entries
                        .iter()
                        .position(|(p, _, _)| path.parent() == Some(p))
                    {
                        self.files.index = i
                    }
                }
                "enter" | "left" | "right" if dir => {
                    self.act(IdeCommand::Explorer(ExplorerAction::Toggle(path)), w, cx)
                }
                _ => return,
            }
            self.files
                .scroll
                .scroll_to_item(self.files.index, gpui::ScrollStrategy::Center);
            cx.notify()
        } else if self.picker.mode == Some(super::Picker::Runs) && m.platform && k == "enter" {
            if let Some((_, _, IdeCommand::Run(super::RunAction::Select(id)))) =
                self.choices(cx).get(self.picker.selected)
            {
                self.act(IdeCommand::Run(super::RunAction::Launch(id.clone())), w, cx)
            } else {
                self.confirm(w, cx)
            }
        } else if self.picker.mode.is_some() && !m.platform {
            match k {
                "escape" => {
                    self.picker.mode = None;
                    self.focus_page(w, cx)
                }
                "tab" if m.shift => self.picker.selected = self.picker.selected.saturating_sub(1),
                "down" | "tab" => {
                    self.picker.selected =
                        (self.picker.selected + 1).min(self.choices(cx).len().saturating_sub(1))
                }
                "up" => self.picker.selected = self.picker.selected.saturating_sub(1),
                "enter" => self.confirm(w, cx),
                _ => return,
            }
            self.picker
                .results_scroll
                .scroll_to_item(self.picker.selected);
            cx.notify()
        } else {
            if k == "escape" && self.page == Page::Review && self.workspace_focus.is_focused(w) {
                self.act(IdeCommand::Back, w, cx)
            } else if self.picker.mode.is_some()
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
