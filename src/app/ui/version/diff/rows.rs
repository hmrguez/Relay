use super::gutter::{fold_seam, gutter_button};
use super::*;
use gpui_component::scroll::{Scrollbar, ScrollbarShow};
use vcs::horizontal::{BAR_HEIGHT, FONT_SIZE, INSET, MARKER};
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
        let gutter_width = g.gutter_width();
        let show_tooltips = !self.overlay_active();
        let ranges = self
            .active_groups()
            .filter(|_| cx.global::<Preferences>().behavior.group_gutter)
            .map(|q| q.outline.edits[q.current.unwrap()].spans.clone());
        let guided = self.active_groups().is_some();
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
        let pending = g
            .pulls
            .draft()
            .filter(|d| pull && g.pulls.review.as_ref().is_some_and(|r| d.matches(r)))
            .map(|d| {
                d.notes(cx)
                    .into_iter()
                    .filter(|(a, _)| a.path == diff.path)
                    .map(|(a, _)| (a.left, a.line))
                    .collect::<HashSet<_>>()
            })
            .unwrap_or_default();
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
                        .w(gutter_width)
                        .h(px(22.))
                        .flex_none()
                        .text_right()
                        .when(pull || ranges.is_some(), |d| {
                            let selected = ranges.as_ref().map_or(pull && active == Some(i), |s| {
                                s[usize::from(!left)].lines.contains(&number)
                            });
                            d.border_l_2()
                                .border_color(tone(if selected { LINK } else { bg }))
                        })
                        .map(|d| {
                            if pull && (l.changed || thread.is_some()) {
                                let key = (left, number);
                                d.child(gutter_button(
                                    key,
                                    thread,
                                    pending.contains(&key),
                                    show_tooltips,
                                    weak.clone(),
                                ))
                            } else {
                                d.pr(px(6.)).child(dim(number.to_string()))
                            }
                        });
                    line = line
                        .when(guided && l.changed, |d| {
                            let weak = weak.clone();
                            d.on_mouse_down(MouseButton::Left, move |_, _, cx| {
                                let _ =
                                    weak.update(cx, |v, cx| v.select_review_line(left, number, cx));
                            })
                        })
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
