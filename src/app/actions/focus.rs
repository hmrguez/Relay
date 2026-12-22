use super::{Cx, Ide, Panel, Picker};
#[cfg(target_os = "macos")]
use crate::app::startup;
use crate::app::{Page, Preferences};
use gpui::{App, Focusable, ModifiersChangedEvent, Window};
use std::time::{Duration, Instant};
impl Ide {
    pub(crate) fn modifiers(&mut self, e: &ModifiersChangedEvent, w: &mut Window, cx: &mut Cx) {
        // Refresh the hover hit-test even when Command changes under a stationary mouse.
        if self.command_held != e.modifiers.platform {
            self.command_held = e.modifiers.platform;
            if matches!(self.page, Page::File(_))
                && self.picker.mode.is_none()
                && self.dialog.is_none()
                && !self.options.open
                && self.drag.is_none()
            {
                if self.command_held {
                    self.editor.docs.dismiss(cx);
                }
                // AppKit doesn't emit mouseMoved for modifier-only changes.
                #[cfg(target_os = "macos")]
                unsafe {
                    startup::relay_refresh_pointer(self.command_held)
                }
            }
        }
        if self.dialog.is_some()
            || self.vcs.pulls.editor.is_some()
            || self.options.open
            || self.data.form.is_some()
            || cx.global::<Preferences>().disable_double_shift
        {
            self.last_shift = None;
            return;
        }
        if e.modifiers.shift
            && !self.shift
            && !e.modifiers.platform
            && !e.modifiers.alt
            && !e.modifiers.control
        {
            if self.last_shift.is_some_and(|t| {
                t.elapsed()
                    < Duration::from_millis(cx.global::<Preferences>().behavior.shift_ms.into())
            }) {
                self.pick(Picker::Files, w, cx);
                self.last_shift = None
            } else {
                self.last_shift = Some(Instant::now())
            }
        }
        self.shift = e.modifiers.shift
    }
    pub(crate) fn cycle_focus(&self, reverse: bool, w: &mut Window, cx: &App) {
        let mut panes = vec![(self.toolbar_focus.clone(), None)];
        if self.panel != Panel::Hidden {
            let target = match self.panel {
                Panel::Commit => Some(self.vcs.message.focus_handle(cx)),
                Panel::Files => Some(self.files.focus.clone()),
                _ => None,
            };
            panes.push((self.sidebar_focus.clone(), target));
        }
        let page = self.page_handle(cx);
        panes.push((self.workspace_focus.clone(), Some(page)));
        if self.split_visible()
            && let Some(f) = self
                .sessions
                .last_agent
                .as_deref()
                .and_then(|id| self.session_focus(id, cx))
        {
            panes.push((self.split_focus.clone(), Some(f)));
        }
        if self.console.visible {
            panes.push((self.console.focus.clone(), None));
        }
        if self.vcs.visible {
            panes.push((self.vcs.log_focus.clone(), Some(self.vcs.log_focus.clone())));
        } else if self.shells.visible
            && let Some(t) = self.shells.tabs.get(self.shells.selected)
        {
            let f = t.term.read(cx).focus.clone();
            panes.push((self.shells.focus.clone(), Some(f)));
        }
        let current = panes
            .iter()
            .position(|(f, _)| f.is_focused(w))
            .or_else(|| panes.iter().position(|(f, _)| f.contains_focused(w, cx)));
        let n = panes.len();
        let next = current.map_or(0, |i| {
            if reverse {
                (i + n - 1) % n
            } else {
                (i + 1) % n
            }
        });
        let (group, target) = &panes[next];
        w.focus(target.as_ref().unwrap_or(group));
        if target.is_none() {
            w.focus_next();
        }
    }
}
