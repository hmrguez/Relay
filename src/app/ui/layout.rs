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

pub(super) fn gutter(pane: Pane, size: f32, fraction: f32, cx: &Cx) -> Div {
    if fraction >= 1. {
        return divider(pane, size, cx);
    }
    if pane.vertical() {
        div().flex_none().h(px(GAP * fraction))
    } else {
        div().flex_none().w(px(GAP * fraction))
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

// Keep only the identity of the outgoing pane while its contents slide
// behind a shrinking clip. Logical state and keyboard focus change at once.
#[derive(Default)]
pub(crate) struct Exits {
    left: Exit<Panel>,
    data: Exit<()>,
    split: Exit<()>,
    dock: Exit<Pane>,
    branches: Exit<()>,
}
struct Exit<T> {
    last: Option<T>,
    since: Option<Instant>,
}
impl<T> Default for Exit<T> {
    fn default() -> Self {
        Self {
            last: None,
            since: None,
        }
    }
}
impl<T: Copy> Exit<T> {
    fn sample(&mut self, live: Option<T>, now: Instant, reduced: bool) -> (Option<T>, f32) {
        if live.is_some() || reduced {
            self.last = live;
            self.since = None;
        }
        if live.is_some() {
            return (live, 1.);
        }
        if self.last.is_none() {
            return (None, 0.);
        }
        let start = *self.since.get_or_insert(now);
        let t = (now.duration_since(start).as_secs_f32() / 0.145).min(1.);
        if t >= 1. {
            self.last = None;
            self.since = None;
        }
        (self.last, 1. - t * t * (3. - 2. * t))
    }
    fn frame(&mut self, live: Option<T>, w: &Window, cx: &App) -> (Option<T>, f32) {
        let result = self.sample(
            live,
            Instant::now(),
            cx.global::<Preferences>().reduce_motion,
        );
        if self.since.is_some() {
            w.request_animation_frame();
        }
        result
    }
}

pub(super) fn clip(view: Div, pane: Pane, extent: f32, fraction: f32) -> Div {
    if fraction >= 1. {
        return view;
    }
    let mut mask = div()
        .relative()
        .flex()
        .flex_none()
        .overflow_hidden()
        .opacity(fraction.sqrt());
    if pane.vertical() {
        mask = mask.flex_col().w_full().h(px(extent * fraction));
    } else {
        mask = mask.h_full().w(px(extent * fraction));
        if matches!(pane, Pane::Sidebar | Pane::Branches) {
            mask = mask.justify_end();
        }
    }
    mask.child(view).child(div().absolute().inset_0().occlude())
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Area {
    Workspace,
    Sidebar,
    Data,
    Session,
    Git,
    Shell,
}

impl Ide {
    fn focused_area(&self, w: &Window, cx: &App) -> Option<Area> {
        [
            (&self.sidebar_focus, Area::Sidebar),
            (&self.console.focus, Area::Data),
            (&self.split_focus, Area::Session),
            (&self.vcs.log_focus, Area::Git),
            (&self.shells.focus, Area::Shell),
            (&self.workspace_focus, Area::Workspace),
        ]
        .into_iter()
        .find_map(|(f, area)| (f.is_focused(w) || f.contains_focused(w, cx)).then_some(area))
    }

    pub(crate) fn focus_area(&self, area: Area, w: &mut Window, cx: &App) {
        let handle = match area {
            Area::Sidebar if self.panel == Panel::Files => Some(self.files.focus.clone()),
            Area::Sidebar if self.panel == Panel::Commit => Some(self.vcs.message.focus_handle(cx)),
            Area::Sidebar if self.panel == Panel::Agents => Some(self.sidebar_focus.clone()),
            Area::Data if self.console.visible => Some(self.console.focus.clone()),
            Area::Git if self.vcs.visible => Some(self.vcs.log_focus.clone()),
            Area::Shell if self.shells.visible => self
                .shells
                .tabs
                .get(self.shells.selected)
                .map(|t| t.read(cx).focus.clone()),
            Area::Session if self.split_visible() => self
                .sessions
                .last_agent
                .as_deref()
                .and_then(|id| self.terminal(id))
                .map(|t| t.read(cx).focus.clone()),
            _ => None,
        };
        w.focus(&handle.unwrap_or_else(|| self.page_handle(cx)));
    }

    pub(crate) fn toggle_maximized(&mut self, w: &mut Window, cx: &App) {
        self.exits = Exits::default();
        self.drag = None;
        let area = self.focused_area(w, cx);
        if let Some(old) = self.zoom.take() {
            if area.is_none() {
                self.focus_area(old, w, cx);
            }
        } else {
            self.zoom = Some(area.unwrap_or(self.last_area));
            if area.is_none() {
                self.focus_area(self.last_area, w, cx);
            }
        }
    }

    fn sidebar(&self, panel: Panel, height: f32, w: &Window, cx: &Cx) -> Div {
        match panel {
            Panel::Commit => self.commit_panel(height, cx),
            Panel::Files => self.project_panel(w, cx),
            _ => self.agent_panel(cx),
        }
        .track_focus(&self.sidebar_focus)
    }

    // Render only the selected surface. Pane visibility, terminal entities and
    // stored divider positions remain untouched until the layout is restored.
    fn maximized(
        &mut self,
        area: Area,
        width: f32,
        height: f32,
        w: &Window,
        cx: &Cx,
    ) -> Option<Div> {
        let view = match area {
            Area::Sidebar if self.panel != Panel::Hidden => self.sidebar(self.panel, height, w, cx),
            Area::Workspace => {
                self.editor.origin = point(px(7.), px(97.));
                self.workspace(height, cx)
                    .track_focus(&self.workspace_focus)
            }
            Area::Data if self.console.visible => {
                self.db_panel(width, cx).track_focus(&self.console.focus)
            }
            Area::Session if self.split_visible() => self
                .session_page(self.sessions.last_agent.as_ref()?, cx)
                .track_focus(&self.split_focus),
            Area::Git if self.vcs.visible => {
                self.log_panel(height, if self.vcs.branches { 1. } else { 0. }, w, cx)
            }
            Area::Shell if self.shells.visible && self.shells.selected < self.shells.tabs.len() => {
                self.bottom(height, cx)
            }
            _ => return None,
        };
        Some(
            col()
                .flex_1()
                .h_full()
                .child(appear(cx, "maximized", view.size_full())),
        )
    }

    pub(super) fn panes(&mut self, w: &Window, cx: &Cx) -> Div {
        let size = w.viewport_size();
        let height = f32::from(size.height) - 46. - 7.;
        if let Some(area) = self.focused_area(w, cx) {
            self.last_area = area;
        }
        if let Some(area) = self.zoom {
            if let Some(view) = self.maximized(area, f32::from(size.width) - 14., height, w, cx) {
                return view;
            }
            self.zoom = None;
        }
        let (left, side_fraction) =
            self.exits
                .left
                .frame((self.panel != Panel::Hidden).then_some(self.panel), w, cx);
        let (right, data_fraction) =
            self.exits
                .data
                .frame(self.console.visible.then_some(()), w, cx);
        let (sidebar, data, available) = widths(
            &self.settings,
            size.width.into(),
            left.is_some(),
            right.is_some(),
        );
        self.editor.origin = point(px(7. + (sidebar + GAP) * side_fraction), px(97.));
        let active = if self.vcs.visible {
            Some(Pane::Git)
        } else if self.shells.visible && !self.shells.tabs.is_empty() {
            Some(Pane::Shell)
        } else {
            None
        };
        let (dock, dock_fraction) = self.exits.dock.frame(active, w, cx);
        let (_, branch_fraction) =
            self.exits
                .branches
                .frame(self.vcs.branches.then_some(()), w, cx);
        let h = match dock {
            Some(Pane::Git) => extent(self.settings.git_height, 320., 160., height - 290.),
            Some(_) => extent(self.settings.bottom, 247., 105., height - 290.),
            None => 0.,
        };
        let top = height - (h + GAP) * dock_fraction;
        let mut middle = div().flex().flex_row().min_w_0().flex_1().min_h_0();
        if let Some(panel) = left {
            let view = self.sidebar(panel, top, w, cx);
            middle = middle
                .child(appear(
                    cx,
                    "sidebar",
                    clip(
                        view.w(px(sidebar)).flex_none(),
                        Pane::Sidebar,
                        sidebar,
                        side_fraction,
                    ),
                ))
                .child(gutter(Pane::Sidebar, sidebar, side_fraction, cx))
        }
        let mut work = div()
            .flex()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .child(self.workspace(top, cx).track_focus(&self.workspace_focus));
        let mut work_height = top;
        let (split, split_fraction) =
            self.exits
                .split
                .frame(self.split_visible().then_some(()), w, cx);
        if split.is_some()
            && matches!(self.page, Page::File(_) | Page::Review)
            && let Some(id) = &self.sessions.last_agent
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
                work_height -= (n + GAP) * split_fraction;
                (
                    Pane::StackedSession,
                    n,
                    self.session_page(id, cx).flex_none().h(px(n)),
                )
            };
            work = work
                .child(gutter(pane, n, split_fraction, cx))
                .child(appear(
                    cx,
                    "split-session",
                    clip(
                        session.track_focus(&self.split_focus),
                        pane,
                        n,
                        split_fraction,
                    ),
                ))
        }
        if self.page == Page::Review {
            self.vcs.fit_review(work_height);
        }
        middle = middle.child(work);
        if right.is_some() {
            middle = middle
                .child(gutter(Pane::Data, data, data_fraction, cx))
                .child(appear(
                    cx,
                    "data-pane",
                    clip(
                        self.db_panel(data, cx).track_focus(&self.console.focus),
                        Pane::Data,
                        data,
                        data_fraction,
                    ),
                ))
        }
        let mut center = col().flex_1().h_full().child(middle);
        if let Some(pane) = dock {
            let (id, view) = match pane {
                Pane::Git => ("git-pane", self.log_panel(h, branch_fraction, w, cx)),
                _ if !self.shells.tabs.is_empty() => ("terminal-pane", self.bottom(h, cx)),
                _ => ("terminal-pane", panel().h(px(h)).flex_none()),
            };
            center = center
                .child(gutter(pane, h, dock_fraction, cx))
                .child(appear(cx, id, clip(view, pane, h, dock_fraction)))
        }
        center
    }
}

#[cfg(test)]
mod tests {
    use super::{Settings, widths};
    #[test]
    fn exits_can_reverse_and_skip_animation() {
        use std::time::{Duration, Instant};
        let start = Instant::now();
        let mut e = super::Exit::default();
        assert_eq!(e.sample(Some(1), start, false), (Some(1), 1.));
        assert_eq!(e.sample(None, start, false), (Some(1), 1.));
        let mid = start + Duration::from_millis(70);
        assert!((0.4..0.6).contains(&e.sample(None, mid, false).1));
        assert_eq!(e.sample(Some(2), mid, false), (Some(2), 1.));
        assert_eq!(e.sample(None, mid, true), (None, 0.));
        e.sample(Some(3), mid, false);
        e.sample(None, mid, false);
        assert_eq!(
            e.sample(None, mid + Duration::from_millis(160), false),
            (None, 0.)
        );
    }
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
