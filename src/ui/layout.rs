use super::*;

const GAP: f32 = 6.;

#[derive(Clone, Copy)]
pub(crate) enum Pane {
    Sidebar,
    Data,
    Session,
    StackedSession,
    Shell,
    Git,
    Branches,
    Details,
    Query,
    Commit,
}

impl Pane {
    fn vertical(self) -> bool {
        matches!(
            self,
            Self::Shell | Self::Git | Self::Query | Self::StackedSession | Self::Commit
        )
    }

    fn setting(self, settings: &mut Settings) -> &mut f32 {
        match self {
            Self::Sidebar => &mut settings.sidebar,
            Self::Data => &mut settings.data_width,
            Self::Session => &mut settings.session_width,
            Self::StackedSession => &mut settings.session_height,
            Self::Shell => &mut settings.bottom,
            Self::Git => &mut settings.git_height,
            Self::Branches => &mut settings.branches_width,
            Self::Details => &mut settings.details_width,
            Self::Query => &mut settings.query_height,
            Self::Commit => &mut settings.commit_height,
        }
    }
}

pub(crate) struct Drag {
    pane: Pane,
    start: Point<Pixels>,
    size: f32,
}

impl Drag {
    pub fn resize(&self, position: Point<Pixels>, settings: &mut Settings) {
        let delta = if self.pane.vertical() {
            position.y - self.start.y
        } else {
            position.x - self.start.x
        };
        let sign = if matches!(self.pane, Pane::Sidebar | Pane::Branches | Pane::Query) {
            1.
        } else {
            -1.
        };
        *self.pane.setting(settings) = (self.size + sign * f32::from(delta)).max(1.);
    }
}

pub(super) fn divider(pane: Pane, size: f32, cx: &Cx) -> Div {
    div()
        .flex_none()
        .rounded_full()
        .map(|d| {
            if pane.vertical() {
                d.h(px(GAP)).w_full().cursor(CursorStyle::ResizeUpDown)
            } else {
                d.w(px(GAP)).h_full().cursor(CursorStyle::ResizeLeftRight)
            }
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |v, e: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                if e.click_count == 2 {
                    v.drag = None;
                    *pane.setting(&mut v.settings) = 0.;
                    v.persist();
                    cx.notify()
                } else {
                    v.drag = Some(Drag {
                        pane,
                        start: e.position,
                        size,
                    })
                }
            }),
        )
}

pub(super) fn extent(saved: f32, default: f32, min: f32, max: f32) -> f32 {
    (if saved > 0. { saved } else { default }).clamp(min, max.max(min))
}

// Reserve room for the editor even when both sidebars have large saved sizes.
fn widths(s: &Settings, available: f32, left: bool, right: bool) -> (f32, f32, f32) {
    let budget = available - 14. - GAP * (left as u8 + right as u8) as f32;
    let sidebar = if left {
        extent(
            s.sidebar,
            268.,
            230.,
            budget - 310. - if right { 230. } else { 0. },
        )
    } else {
        0.
    };
    let data = if right {
        extent(s.data_width, 295., 230., budget - sidebar - 310.)
    } else {
        0.
    };
    (sidebar, data, budget - sidebar - data)
}

impl Ide {
    pub(super) fn panes(&mut self, w: &Window, cx: &Cx) -> Div {
        let size = w.viewport_size();
        let left = self.panel != Panel::Hidden;
        let (sidebar, data, available) =
            widths(&self.settings, size.width.into(), left, self.show_db);
        self.editor_origin = point(px(7. + if left { sidebar + GAP } else { 0. }), px(97.));
        let height = f32::from(size.height) - 72.;
        let dock = if self.vcs.visible {
            Some((
                Pane::Git,
                extent(self.settings.git_height, 320., 160., height - 290.),
            ))
        } else if self.show_shell && !self.shells.is_empty() {
            Some((
                Pane::Shell,
                extent(self.settings.bottom, 247., 105., height - 290.),
            ))
        } else {
            None
        };
        let top = height - dock.map_or(0., |(_, h)| h + GAP);
        let mut middle = div().flex().flex_row().min_w_0().flex_1().min_h_0();
        if left {
            let view = match self.panel {
                Panel::Commit => self.commit_panel(top, cx),
                Panel::Files => self.project_panel(w, cx),
                _ => self.agent_panel(cx),
            };
            middle = middle
                .child(appear(
                    cx,
                    "sidebar",
                    view.track_focus(&self.sidebar_focus)
                        .w(px(sidebar))
                        .flex_none(),
                ))
                .child(divider(Pane::Sidebar, sidebar, cx))
        }
        let mut work = div()
            .flex()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .child(self.workspace(top, cx));
        let mut work_height = top;
        if self.split_visible()
            && let Some(id) = &self.last_agent
        {
            let min = if self.page == Page::Review {
                310.
            } else {
                250.
            };
            let (pane, n, session) = if available >= min + 260. {
                let n = extent(
                    self.settings.session_width,
                    available * 0.46,
                    250.,
                    available - min - GAP,
                );
                (
                    Pane::Session,
                    n,
                    self.session_page(id, cx).flex_none().w(px(n)),
                )
            } else {
                work = work.flex_col();
                let n = extent(self.settings.session_height, top * 0.5, 130., top - 136.);
                work_height -= n + GAP;
                (
                    Pane::StackedSession,
                    n,
                    self.session_page(id, cx).flex_none().h(px(n)),
                )
            };
            work = work
                .child(divider(pane, n, cx))
                .child(appear(cx, "split-session", session))
        }
        if self.page == Page::Review {
            self.vcs.fit_review(work_height);
        }
        middle = middle.child(work);
        if self.show_db {
            middle = middle.child(divider(Pane::Data, data, cx)).child(appear(
                cx,
                "data-pane",
                self.db_panel(data, cx).track_focus(&self.data_focus),
            ))
        }
        let mut center = col().flex_1().h_full().child(middle);
        if let Some((pane, h)) = dock {
            center = center
                .child(divider(pane, h, cx))
                .child(if self.vcs.visible {
                    appear(cx, "git-pane", self.log_panel(h, w, cx))
                } else {
                    appear(cx, "terminal-pane", self.bottom(h, cx))
                })
        }
        center
    }
}

#[cfg(test)]
mod tests {
    use super::{Settings, widths};
    #[test]
    fn sidebars_leave_room_for_work() {
        for n in [800., 960., 1280., 2100.] {
            for saved in [0., 1., 320., 2000.] {
                let s = Settings {
                    sidebar: saved,
                    data_width: saved,
                    ..Default::default()
                };
                let (l, r, c) = widths(&s, n, true, true);
                assert!(l >= 230. && r >= 230. && c >= 310.);
                assert_eq!(l + r + c + 26., n);
            }
        }
    }
}
