use super::{TestAppContext, px, setup, size};

#[gpui::test]
fn pull_filters_fill_the_row_as_the_sidebar_resizes(cx: &mut TestAppContext) {
    let (_dir, ide, cx) = setup(cx);
    let mut previous = [px(0.); 4];
    for width in [230., 268., 420.] {
        cx.update(|_, cx| {
            ide.update(cx, |v, cx| {
                v.vcs.pulls.browsing = true;
                v.settings.sidebar = width;
                cx.notify();
            })
        });
        cx.run_until_parked();
        let search = cx.debug_bounds("pr-search").unwrap();
        let mut left = search.left();
        let filters = [
            "pr-filter-All",
            "pr-filter-Mine",
            "pr-filter-Assigned",
            "pr-filter-Requested",
        ];
        for (id, last) in filters.into_iter().zip(&mut previous) {
            let button = cx.debug_bounds(id).unwrap();
            assert!((px(0.)..=px(1.)).contains(&(button.left() - left)));
            assert!(button.size.width > *last);
            *last = button.size.width;
            left = button.right();
        }
        assert_eq!(left, search.right());
    }
}

#[gpui::test]
fn long_paths_share_one_row_with_the_change_counts(cx: &mut TestAppContext) {
    let (_dir, ide, cx) = setup(cx);
    cx.update(|_, cx| {
        ide.update(cx, |v, cx| {
            let file = &mut v.vcs.pulls.review.as_mut().unwrap().files[0];
            file.filename =
                "src/views/日本語/components/LongDepartureBoardComponent.test.tsx".into();
            file.additions = 1234;
            file.deletions = 678;
            cx.notify();
        })
    });
    cx.simulate_resize(size(px(800.), px(540.)));
    cx.run_until_parked();
    let row = cx.debug_bounds("pr-file-0").unwrap();
    let name = cx.debug_bounds("pr-filename-0").unwrap();
    let counts = cx.debug_bounds("pr-counts-0").unwrap();
    assert_eq!(row.size.height, px(29.));
    assert_eq!(cx.debug_bounds("pr-file-1").unwrap().top(), row.bottom());
    assert_eq!(name.center().y, counts.center().y);
    assert!(name.size.width > px(40.) && name.right() < counts.left());
    assert!(counts.right() <= row.right());
}
