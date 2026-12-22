use super::*;
use vcs::pulls::Editor;
pub(super) fn fold_seam() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |b, _, w, _| {
            let half_waves = (f32::from(b.size.width) / 8.).round().max(1.) as usize;
            let step = b.size.width / half_waves as f32;
            let start = b.origin + point(px(0.), b.size.height / 2.);
            let mut path = PathBuilder::stroke(px(1.));
            path.move_to(start);
            for i in 0..half_waves {
                let y = if i % 2 == 0 { px(-3.) } else { px(3.) };
                path.curve_to(
                    start + point(step * (i + 1) as f32, px(0.)),
                    start + point(step * (i as f32 + 0.5), y),
                );
            }
            if let Ok(path) = path.build() {
                w.paint_path(path, Hsla::from(tone(MUTED)).opacity(0.42));
            }
        },
    )
    .flex_1()
    .h(px(8.))
}

pub(super) fn gutter_button(
    (left, number): (bool, usize),
    thread: Option<usize>,
    pending: bool,
    show_tooltips: bool,
    weak: WeakEntity<Ide>,
) -> Stateful<Div> {
    let tip = if thread.is_some() {
        "Show thread"
    } else if pending {
        "Edit pending comment"
    } else {
        "Add line comment"
    };
    row()
        .id((if left { "old-line" } else { "new-line" }, number))
        .group("pr-line")
        .debug_selector(move || format!("pr-line-{left}-{number}"))
        .size_full()
        .justify_center()
        .cursor_pointer()
        .map(|d| {
            if thread.is_some() || pending {
                d.bg(tone(SELECTED))
                    .child(icon("messages").text_color(tone(if pending { WARNING } else { LINK })))
            } else {
                d.relative()
                    .hover(|d| d.bg(tone(ACCENT)))
                    .child(
                        dim(number.to_string())
                            .w_full()
                            .text_right()
                            .pr(px(6.))
                            .group_hover("pr-line", |d| d.invisible()),
                    )
                    .child(
                        icon("plus")
                            .absolute()
                            .text_color(tone(ON_ACCENT))
                            .invisible()
                            .group_hover("pr-line", |d| d.visible()),
                    )
            }
        })
        .when(show_tooltips, |d| {
            d.tooltip(move |w, cx| Tooltip::new(tip).build(w, cx))
        })
        .on_click(move |_, w, cx| {
            let _ = weak.update(cx, |v, cx| {
                let action = if let Some(index) = thread {
                    let id = v
                        .vcs
                        .pulls
                        .review
                        .as_ref()
                        .and_then(|r| r.discussion.review_threads.get(index))
                        .and_then(|t| t.comments.first())
                        .and_then(|c| c.database_id);
                    id.map_or(P::Thread(index), |id| P::Edit(Editor::Reply(id)))
                } else {
                    P::Edit(Editor::Line(git::pulls::Anchor {
                        path: v.vcs.diff.path.clone(),
                        left,
                        line: number,
                    }))
                };
                v.act(pr(action), w, cx);
            });
        })
}
