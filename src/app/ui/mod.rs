mod accessibility;
mod action_icons;
mod agents;
mod assets;
mod data;
pub(super) mod dialogs;
pub(super) mod docs;
mod explorer;
mod file_icons;
pub(super) mod layout;
#[cfg(test)]
mod lists_test;
pub(super) mod markdown;
mod marks;
use marks::Mark;
pub(super) mod options;
mod overlay;
mod preview;
mod runs;
mod terminal_header;
mod test_results;
mod toolbar;
mod version;
mod widgets;
mod workspace;

use super::*;
use IdeCommand as A;
use actions::hint;
pub(super) use assets::Assets;
pub(super) use explorer::FolderMotion;
use file_icons::{file_icon, folders::folder_icon};
use gpui_component::{input::Input, tooltip::Tooltip};
use layout::{Pane, divider, extent};
pub(super) use options::appearance;
use palette::{Token, Token::*, tone};
pub(super) use version::branches;
use widgets::*;
impl Ide {
    pub(super) fn overlay_active(&self) -> bool {
        self.dialog.is_some()
            || self.options.open
            || self.data.form.is_some()
            || self.picker.mode.is_some()
            || self.vcs.menu.is_some()
            || self.vcs.pulls.editor.is_some()
    }
    fn history_button(&mut self, back: bool, w: &mut Window, cx: &mut Cx) {
        if self.overlay_active() {
            return;
        }
        cx.stop_propagation();
        self.act(if back { A::Back } else { A::Forward }, w, cx);
    }

    fn pointer_action(&mut self, action: A, w: &mut Window, cx: &mut Cx) {
        let picker = matches!(action, A::Pick(_));
        self.act(action, w, cx);
        if picker && !(self.picker.mode == Some(Picker::Branches) && w.mouse_position().y < px(46.))
        {
            self.picker.anchor = Some(w.mouse_position());
        }
    }
}
impl Render for Ide {
    fn render(&mut self, w: &mut Window, cx: &mut Cx) -> impl IntoElement {
        self.tick_folders(w, cx);
        if self.status.is_empty() {
            self.status_since = None;
        } else if self
            .status_since
            .as_ref()
            .is_none_or(|(msg, _)| msg != &self.status)
        {
            self.status_since = Some((self.status.clone(), Instant::now()));
        }
        let center = self.panes(w, cx);
        let docs = self.editor.docs.view(w, cx);
        col()
            .size_full()
            .relative()
            .track_focus(&self.focus)
            .text_color(tone(INK))
            .text_size(px(13.))
            .line_height(px(18.))
            .bg(tone(FRAME))
            .whitespace_nowrap()
            .on_action(cx.listener(Self::menu))
            .on_mouse_down(
                MouseButton::Navigate(NavigationDirection::Back),
                cx.listener(|v, _, w, cx| v.history_button(true, w, cx)),
            )
            .on_mouse_down(
                MouseButton::Navigate(NavigationDirection::Forward),
                cx.listener(|v, _, w, cx| v.history_button(false, w, cx)),
            )
            .on_modifiers_changed(cx.listener(Self::modifiers))
            .on_mouse_move(cx.listener(|v, e: &MouseMoveEvent, _, cx| {
                if e.modifiers.platform {
                    v.editor.docs.dismiss(cx);
                } else {
                    v.editor.docs.moved(e.position, cx);
                }
                if !e.dragging() {
                    v.drag = None;
                    return;
                }
                let Some(drag) = &v.drag else { return };
                drag.resize(e.position, &mut v.settings);
                cx.notify()
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|v, _, _, _| {
                    if v.drag.take().is_some() {
                        v.persist()
                    }
                }),
            )
            // Invalidate pending hover tooltips when an overlay takes the pointer.
            .child(
                self.toolbar(w, cx)
                    .track_focus(&self.toolbar_focus)
                    .id(("toolbar", self.overlay_active() as usize)),
            )
            .child(row().flex_1().min_h_0().px(px(7.)).pb(px(7.)).child(center))
            .when(
                self.ready && !self.status.is_empty() && self.picker.mode.is_none(),
                |d| {
                    d.child(
                        row()
                            .id("status")
                            .absolute()
                            .right(px(19.))
                            .when_else(
                                self.visible_chat().is_some_and(|id| {
                                    self.sessions
                                        .chats
                                        .iter()
                                        .any(|c| c.info.id == id && c.draft(cx).is_some())
                                }),
                                |d| d.top(px(100.)),
                                |d| d.bottom(px(19.)),
                            )
                            .max_w(relative(0.65))
                            .px(px(12.))
                            .py(px(8.))
                            .gap(px(10.))
                            .bg(tone(MENU))
                            .rounded(px(9.))
                            .border_1()
                            .border_color(tone(EDGE))
                            .shadow_lg()
                            .occlude()
                            .child(div().truncate().child(self.status.clone()))
                            .child(icon("close").size(px(13.)))
                            .cursor_pointer()
                            .on_click(cx.listener(|v, _, _, cx| {
                                v.status.clear();
                                cx.notify()
                            }))
                            .tooltip({
                                let message = self.status.clone();
                                move |w, cx| Tooltip::new(message.clone()).build(w, cx)
                            }),
                    )
                },
            )
            .children(docs)
            .children(self.claude_panel(cx))
            .children(self.review_popup(w, cx))
            .when_some(self.data.form.as_ref(), |d, f| {
                d.child(self.source_form(f, cx))
            })
            .when_some(self.vcs.menu, |d, p| d.child(self.git_menu(p, w, cx)))
            .when_some(self.picker.mode.as_ref(), |d, m| {
                d.child(self.overlay(m, w, cx))
            })
            .when(self.options.open, |d| d.child(self.options_view(w, cx)))
            .when_some(self.dialog.as_ref(), |d, dialog| {
                d.child(self.dialog_view(dialog, cx))
            })
    }
}
