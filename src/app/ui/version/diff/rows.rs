use super::*;
use gpui_component::scroll::{Scrollbar, ScrollbarShow};
use vcs::horizontal::{BAR_HEIGHT, FONT_SIZE, INSET, LINE_NUMBER, MARKER};
impl Ide {
    pub(super) fn diff_rows(&self, cx: &Cx) -> Div {
        let g = &self.vcs;
        let diff = g.diff.clone();
        let unified = g.unified;
        let expanded = g.expanded;
        let wrap = g.wrapped.is_some();
        let x = g.horizontal.offset();
        let text_width = g.horizontal.longest.ceil();
        let weak = cx.weak_entity();
        let pull = g.pull_source().is_some();
        let active = g.diff.hunks.get(g.hunk).copied();
        let mut threads = HashMap::new();
        if pull && let Some(review) = &g.pulls.review {
            for (i, t) in review.discussion.review_threads.iter().enumerate() {
                if t.path == diff.path
                    && !t.is_outdated
                    && let Some(line) = t.line
                {
                    threads.insert((t.diff_side == "LEFT", line), i);
                }
            }
        }
        let render = move |index: usize| {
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
                            let _ =
                                weak.update(cx, |v, cx| v.act(A::Git(GitAction::Expand), w, cx));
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
                    .items_start()
                    .min_h(px(22.))
                    .bg(tone(bg))
                    .overflow_hidden()
                    .border_r_1()
                    .border_color(tone(HOVER));
                if let Some(line_data) = v {
                    let text = StyledText::new(line_data.text.clone())
                        .with_highlights(line_data.styles.clone());
                    let number = line_data.number;
                    let thread = threads
                        .get(&(left, number))
                        .or_else(|| {
                            if unified && !l.changed {
                                threads.get(&(true, l.a.as_ref()?.number))
                            } else {
                                None
                            }
                        })
                        .copied();
                    let gutter = div()
                        .w(LINE_NUMBER)
                        .h(px(22.))
                        .flex_none()
                        .text_right()
                        .when(pull && active == Some(i), |d| {
                            d.border_l_2().border_color(tone(LINK))
                        })
                        .map(|d| {
                            if let Some(t) = thread {
                                let weak = weak.clone();
                                d.child(
                                    row()
                                        .id((if left { "old-line" } else { "new-line" }, number))
                                        .size_full()
                                        .justify_center()
                                        .cursor_pointer()
                                        .bg(tone(SELECTED))
                                        .child(icon("messages").text_color(tone(LINK)))
                                        .tooltip(|w, cx| Tooltip::new("Show thread").build(w, cx))
                                        .on_click(move |_, w, cx| {
                                            let _ = weak
                                                .update(cx, |v, cx| v.act(pr(P::Thread(t)), w, cx));
                                        }),
                                )
                            } else {
                                d.pr(px(6.)).child(dim(number.to_string()))
                            }
                        });
                    line = line
                        .child(gutter)
                        .when(unified, |d| {
                            d.child(div().w(MARKER).flex_none().child(if !l.changed {
                                " "
                            } else if left {
                                "−"
                            } else {
                                "+"
                            }))
                        })
                        .child(if wrap {
                            div()
                                .min_w_0()
                                .flex_1()
                                .px(INSET)
                                .whitespace_normal()
                                .child(text)
                        } else {
                            div()
                                .relative()
                                .flex_1()
                                .min_w_0()
                                .h(px(22.))
                                .overflow_hidden()
                                .child(
                                    div()
                                        .absolute()
                                        .left(INSET + x)
                                        .debug_selector(move || format!("diff-text-{index}-{left}"))
                                        .w(text_width)
                                        .child(text),
                                )
                        });
                }
                line
            };
            div()
                .flex()
                .flex_row()
                .w_full()
                .line_height(px(22.))
                .debug_selector(move || format!("diff-row-{index}"))
                .child(cell(!unified || left))
                .when(!unified, |d| d.child(cell(false)))
        };
        let list = if let Some(state) = &g.wrapped {
            list(state.clone(), move |index, _, _| {
                render(index).into_any_element()
            })
            .w_full()
            .flex_1()
            .into_any_element()
        } else {
            uniform_list("diff-rows", g.row_count(), move |range, _, _| {
                range.map(&render).collect()
            })
            .track_scroll(g.scroll.clone())
            .w_full()
            .flex_1()
            .into_any_element()
        };
        col()
            .flex_1()
            .text_size(FONT_SIZE)
            .font_family(Theme::global(cx).mono_font_family.clone())
            .text_color(tone(CODE))
            .on_scroll_wheel(cx.listener(|v, e: &ScrollWheelEvent, _, cx| {
                let dx = e.delta.pixel_delta(px(22.)).x;
                if dx != px(0.) && v.vcs.horizontal.overflowing() {
                    v.vcs.horizontal.pan(dx);
                    cx.notify()
                }
            }))
            .child(list)
            .when(g.horizontal.overflowing(), |d| {
                d.child(
                    div()
                        .relative()
                        .w_full()
                        .h(px(BAR_HEIGHT))
                        .flex_none()
                        .debug_selector(|| "diff-horizontal-scrollbar".into())
                        .child(
                            Scrollbar::horizontal(&g.horizontal.handle)
                                .scroll_size(size(g.horizontal.content_width, px(BAR_HEIGHT)))
                                .scrollbar_show(ScrollbarShow::Always),
                        ),
                )
            })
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
