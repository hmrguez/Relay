use super::*;
impl Ide {
    pub(super) fn diff_rows(&self, cx: &Cx) -> Div {
        let g = &self.vcs;
        let diff = g.diff.clone();
        let unified = g.unified;
        let expanded = g.expanded;
        let count = if !expanded {
            if unified {
                diff.compact_unified.len()
            } else {
                diff.compact.len()
            }
        } else if unified {
            diff.unified.len()
        } else {
            diff.rows.len()
        };
        let x = g.x;
        let weak = cx.weak_entity();
        let list = uniform_list("diff-rows", count, move |range, _, _| {
            range
                .map(|index| {
                    let (index, hidden) = if expanded {
                        (index, 0)
                    } else if unified {
                        diff.compact_unified[index]
                    } else {
                        diff.compact[index]
                    };
                    if hidden > 0 {
                        let weak = weak.clone();
                        return row().w_full().h(px(22.)).child(
                            row()
                                .id(("fold", index))
                                .size_full()
                                .justify_center()
                                .text_color(tone(MUTED))
                                .text_size(px(11.))
                                .gap(px(7.))
                                .cursor_pointer()
                                .hover(|d| d.bg(tone(HOVER)))
                                .child(fold_seam())
                                .child(icon("unfold-lines").size(px(13.)))
                                .child(format!("{hidden} unchanged lines"))
                                .child(fold_seam())
                                .on_click(move |_, w, cx| {
                                    let _ = weak.update(cx, |v, cx| {
                                        v.act(A::Git(GitAction::Expand), w, cx)
                                    });
                                }),
                        );
                    }
                    let (i, left) = if unified {
                        diff.unified[index]
                    } else {
                        (index, false)
                    };
                    let l = &diff.rows[i];
                    let cell = |left: bool| {
                        let v = if left { &l.a } else { &l.b };
                        let bg = if !l.changed {
                            EDITOR
                        } else if v.is_none() {
                            RAISED
                        } else if !unified && l.a.is_some() && l.b.is_some() {
                            MODIFIED
                        } else if left {
                            REMOVED
                        } else {
                            ADDED
                        };
                        let mut line = row()
                            .w(relative(if unified { 1. } else { 0.5 }))
                            .flex_none()
                            .h(px(22.))
                            .bg(tone(bg))
                            .overflow_hidden()
                            .border_r_1()
                            .border_color(tone(HOVER));
                        if let Some(line_data) = v {
                            let text = StyledText::new(line_data.text.clone())
                                .with_highlights(line_data.styles.clone());
                            line = line
                                .child(
                                    dim(line_data.number.to_string())
                                        .w(px(43.))
                                        .pr(px(6.))
                                        .text_right()
                                        .flex_none(),
                                )
                                .when(unified, |d| {
                                    d.child(if !l.changed {
                                        " "
                                    } else if left {
                                        "−"
                                    } else {
                                        "+"
                                    })
                                })
                                .child(
                                    div()
                                        .relative()
                                        .flex_1()
                                        .min_w_0()
                                        .h_full()
                                        .overflow_hidden()
                                        .child(
                                            div()
                                                .absolute()
                                                .left(px(5. - x))
                                                .w(px((line_data.text.len() as f32 * 14.).max(50.)))
                                                .child(text),
                                        ),
                                );
                        }
                        line
                    };
                    row()
                        .w_full()
                        .h(px(22.))
                        .child(cell(!unified || left))
                        .when(!unified, |d| d.child(cell(false)))
                })
                .collect()
        })
        .track_scroll(g.scroll.clone())
        .w_full()
        .flex_1();
        col()
            .flex_1()
            .font_family(Theme::global(cx).mono_font_family.clone())
            .text_color(tone(CODE))
            .on_scroll_wheel(cx.listener(|v, e: &ScrollWheelEvent, _, cx| {
                let dx = f32::from(e.delta.pixel_delta(px(22.)).x);
                if dx != 0. {
                    v.vcs.pan_horizontal(-dx);
                    cx.notify()
                }
            }))
            .child(list)
    }
}
fn fold_seam() -> impl IntoElement {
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
