use super::{Modifiers, P, Panel, TestAppContext, pr, px, setup};

#[gpui::test]
fn stack_controls_follow_the_review_at_minimum_sidebar_width(cx: &mut TestAppContext) {
    let (_dir, ide, cx) = setup(cx);
    assert!(cx.debug_bounds("pr-stack").is_none());
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            v.settings.sidebar = 230.;
            let p = &mut v.vcs.pulls;
            let mut next = p.rows[0].clone();
            next.url = "https://github.com/example/test/pull/42".into();
            next.number = 42;
            next.base_ref_name = "feature".into();
            next.head_ref_name = "follow-up".into();
            p.rows.insert(0, next);
            p.review
                .as_mut()
                .unwrap()
                .pull
                .refresh_stack(&v.root, &mut p.rows);
            v.act(pr(P::File(0)), w, cx);
        })
    });
    cx.run_until_parked();
    let title = cx.debug_bounds("pr-title").unwrap();
    let chip = cx.debug_bounds("pr-stack").unwrap();
    let prev = cx.debug_bounds("pr-stack-previous").unwrap();
    let next = cx.debug_bounds("pr-stack-next").unwrap();
    assert!(title.left() < prev.left() && next.right() <= title.right());
    assert!(prev.right() <= chip.left() && chip.right() <= next.left());
    cx.simulate_click(prev.center(), Modifiers::default());
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            assert_eq!(v.vcs.pulls.current().unwrap().number, 1);
            v.act(pr(P::Back), w, cx);
        })
    });
    cx.run_until_parked();
    for (row, chip) in [("pull-0", "pull-stack-0"), ("pull-1", "pull-stack-1")] {
        let row = cx.debug_bounds(row).unwrap();
        let chip = cx.debug_bounds(chip).unwrap();
        assert_eq!(row.size.height, px(53.));
        assert!(row.left() < chip.left() && chip.right() <= row.right());
    }
    cx.update(|_, cx| {
        ide.update(cx, |v, cx| {
            v.panel = Panel::Hidden;
            cx.notify();
        })
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("pr-stack-next").is_some());
}

#[gpui::test]
fn stepping_opens_the_neighbor_even_when_filtered_out(cx: &mut TestAppContext) {
    let (_dir, ide, cx) = setup(cx);
    cx.update(|w, cx| {
        ide.update(cx, |v, cx| {
            let p = &mut v.vcs.pulls;
            let mut parent = p.rows[0].clone();
            // An offline fixture cannot start a real GitHub request.
            parent.url = "offline/pull/3".into();
            parent.number = 3;
            parent.base_ref_name = "trunk".into();
            parent.head_ref_name = "main".into();
            p.rows.push(parent);
            p.review
                .as_mut()
                .unwrap()
                .pull
                .refresh_stack(&v.root, &mut p.rows);
            p.rows.pop();
            p.viewed.insert(0);
            v.act(pr(P::Stack(false)), w, cx);
            let p = &v.vcs.pulls;
            let opening = p.opening.as_ref().unwrap();
            assert_eq!(opening.number, 3);
            assert_eq!(opening.stack.as_ref().unwrap().label(), "1 / 2");
            assert!(p.viewed.is_empty() && p.busy && !p.browsing);
            assert_eq!(p.rows.len(), 1);
            v.act(pr(P::Back), w, cx);
        })
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        let p = &ide.read(cx).vcs.pulls;
        assert!(p.browsing && p.opening.is_none() && p.error.is_empty());
    });
}
