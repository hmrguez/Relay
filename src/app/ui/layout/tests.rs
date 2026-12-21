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
            let (l, r, c) = widths(&s, &Default::default(), n, true, true);
            assert!(l >= 230. && r >= 230. && c >= 310.);
            assert_eq!(l + r + c + 26., n);
        }
    }
}
