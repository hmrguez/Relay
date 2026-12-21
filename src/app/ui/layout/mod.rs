mod focus;
mod panes;
#[cfg(test)]
mod tests;
use super::*;

pub(super) const GAP: f32 = 6.;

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
fn widths(
    s: &Settings,
    defaults: &preferences::Behavior,
    available: f32,
    left: bool,
    right: bool,
) -> (f32, f32, f32) {
    let budget = available - 14. - GAP * (left as u8 + right as u8) as f32;
    let sidebar = if left {
        extent(
            s.sidebar,
            defaults.sidebar_width.into(),
            230.,
            budget - 310. - if right { 230. } else { 0. },
        )
    } else {
        0.
    };
    let data = if right {
        extent(
            s.data_width,
            defaults.data_width.into(),
            230.,
            budget - sidebar - 310.,
        )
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
