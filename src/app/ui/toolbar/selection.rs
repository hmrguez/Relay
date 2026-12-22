use super::*;

struct Selection {
    selected: bool,
    phase: f32,
    last: Instant,
}

impl Selection {
    fn sample(previous: Option<Self>, selected: bool, now: Instant, reduced: bool) -> Self {
        // Advance in the previous direction before reversing, so a second
        // click retraces the same curve without jumping to either endpoint.
        let phase = if let Some(old) = previous.filter(|_| !reduced) {
            let step = now.duration_since(old.last).as_secs_f32() / 0.150;
            if old.selected {
                (old.phase + step).min(1.)
            } else {
                (old.phase - step).max(0.)
            }
        } else {
            f32::from(selected)
        };
        Self {
            selected,
            phase,
            last: now,
        }
    }

    fn moving(&self) -> bool {
        self.phase != f32::from(self.selected)
    }
}

pub(super) fn style(
    button: Stateful<Div>,
    id: &'static str,
    selected: bool,
    w: &mut Window,
    reduced: bool,
) -> Stateful<Div> {
    let fraction = w.with_global_id(id.into(), |id, w| {
        w.with_element_state(id, |previous, w| {
            let state = Selection::sample(previous, selected, Instant::now(), reduced);
            if state.moving() {
                w.request_animation_frame();
            }
            (ease_in_out(state.phase), state)
        })
    });
    // Start at half the button width so the first frame is a true circle.
    button
        .rounded(px(14. - 6. * fraction))
        .bg(Hsla::from(tone(SELECTED)).opacity(fraction))
}

#[cfg(test)]
mod tests {
    use super::{Duration, Instant, Selection};

    #[test]
    fn selection_starts_settled_and_reverses_in_place() {
        let start = Instant::now();
        let initial = Selection::sample(None, false, start, false);
        assert!(!initial.moving());
        let opening = Selection::sample(Some(initial), true, start, false);
        assert!(opening.moving());
        assert_eq!(opening.phase, 0.);
        let mid = start + Duration::from_millis(75);
        let closing = Selection::sample(Some(opening), false, mid, false);
        assert_eq!(closing.phase, 0.5);
        let closed =
            Selection::sample(Some(closing), false, mid + Duration::from_millis(75), false);
        assert!(!closed.moving());
        assert_eq!(closed.phase, 0.);
    }

    #[test]
    fn reduced_motion_settles_immediately() {
        let start = Instant::now();
        let initial = Selection::sample(None, true, start, false);
        assert_eq!(initial.phase, 1.);
        let closing = Selection::sample(Some(initial), false, start, false);
        assert!(closing.moving());
        let closed = Selection::sample(Some(closing), false, start, true);
        assert!(!closed.moving());
        assert_eq!(closed.phase, 0.);
    }
}
