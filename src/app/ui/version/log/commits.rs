use super::*;

const STROKE: Pixels = px(1.);
const LANE_WIDTH: Pixels = px(13.);

fn lane_x(lane: usize) -> Pixels {
    LANE_WIDTH * lane + px(11.)
}

fn lane_center(bounds: Bounds<Pixels>, lane: usize, scale: f32) -> Point<Pixels> {
    // Snap the stroke's left edge, then use its exact center for both paths and dots.
    let left = bounds.left() + lane_x(lane) - STROKE / 2.;
    point(
        (left * scale).round() / scale + STROKE / 2.,
        bounds.center().y,
    )
}

fn graph(row: &git::Commit, layout: &vcs::GraphRow) -> Canvas<()> {
    let vcs::GraphRow {
        lane,
        incoming,
        outgoing,
        inserted,
        existing_parents,
    } = layout.clone();
    let colors = [LANE1, LANE2, LANE3, LANE4, LANE5];
    let has_refs = !row.refs.is_empty();
    canvas(
        |_, _, _| (),
        move |bounds, _, w, _| {
            let width = w.content_mask().bounds.right() - bounds.left();
            let visible = (width / LANE_WIDTH).ceil() as usize + 1;
            let scale = w.scale_factor();
            let center = |i| lane_center(bounds, i, scale);
            let color = |i: usize| tone(colors[i % colors.len()]);
            let mut connect = |from, to, i| {
                let mut path = PathBuilder::stroke(STROKE);
                path.move_to(from);
                path.line_to(to);
                if let Ok(path) = path.build() {
                    w.paint_path(path, color(i));
                }
            };
            for i in 0..incoming.min(visible) {
                let mid = center(i);
                connect(point(mid.x, bounds.top()), mid, i);
            }
            let mut down = |a, b| connect(center(a), point(center(b).x, bounds.bottom()), b);
            for b in existing_parents {
                down(lane, b);
            }
            for b in 0..outgoing.min(visible + inserted) {
                let from = if b < lane {
                    b
                } else if b < lane + inserted {
                    lane
                } else {
                    b - inserted + 1
                };
                down(from, b);
            }

            let circle = |diameter: Pixels, bg| {
                let rect = Bounds::centered_at(center(lane), size(diameter, diameter));
                fill(rect, bg).corner_radii(diameter / 2.)
            };
            if has_refs {
                w.paint_quad(
                    circle(px(12.), tone(BG))
                        .border_widths(px(2.))
                        .border_color(color(lane)),
                );
            }
            w.paint_quad(circle(px(if has_refs { 4. } else { 7. }), color(lane)));
        },
    )
    .flex_none()
    .w(lane_x(outgoing.max(lane + 1)))
    .h_full()
}

impl Ide {
    pub(super) fn log_commits(&self, width: f32, cx: &Cx) -> Div {
        let g = &self.vcs;
        let f = &g.filter;
        let mut tools = strip()
            .px(px(3.))
            .gap(px(7.))
            .child(text_field(&g.search).w(px(185.)).min_w(px(90.)));
        for label in ["Branch", "User", "Date"] {
            tools = tools.child(
                filter_control(label, A::Pick(Picker::GitFilter(label)), cx)
                    .flex_none()
                    .child(dim(label))
                    .child(down()),
            )
        }
        tools = tools
            .child(spacer())
            .child(tool(
                "refresh",
                "Refresh Log",
                A::Git(GitAction::Refresh),
                cx,
            ))
            .when(width > 570., |d| {
                d.child(tool(
                    "branch",
                    "Filter Branches",
                    A::Git(GitAction::Branches),
                    cx,
                ))
                .child(tool(
                    "filter-clear",
                    "Clear Log Filters",
                    A::Git(GitAction::Filter(Default::default())),
                    cx,
                ))
            });
        let matches = g.matching(cx);
        let older = g.log.len() >= f.limit.max(500);
        let count = matches.len().max(1) + usize::from(older);
        let list = uniform_list(
            "log-list",
            count,
            cx.processor(move |v, range: std::ops::Range<usize>, _, cx| {
                range.map(|pos| v.commit_row(pos, width, cx)).collect()
            }),
        )
        .track_scroll(g.log_scroll.clone())
        .flex_1()
        .w_full();
        col()
            .flex_1()
            .h_full()
            .overflow_hidden()
            .child(tools)
            .child(col().flex_1().px(px(4.)).bg(tone(BG)).child(list))
    }

    fn commit_row(&self, pos: usize, width: f32, cx: &Cx) -> AnyElement {
        let g = &self.vcs;
        let Some(&i) = g.matching(cx).get(pos) else {
            if pos == 0 {
                return row()
                    .debug_selector(|| "log-empty".into())
                    .h(px(24.))
                    .pl(px(10.))
                    .child(dim(if g.error.is_empty() {
                        "No commits".into()
                    } else {
                        g.error.clone()
                    }))
                    .into_any_element();
            }
            return click("older", A::Git(GitAction::More), cx)
                .debug_selector(|| "log-older".into())
                .w_full()
                .h(px(24.))
                .child("Load Older Commits…")
                .into_any_element();
        };
        let r = &g.log[i];
        let hash = r.hash.clone();
        let msg = format!(
            "{}  {}  {}  {}  {}",
            hash, r.subject, r.author, r.date, r.refs
        );
        let prefs = &cx.global::<Preferences>().behavior;
        list_item(("commit-row", i), A::Git(GitAction::Select(i)), cx)
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |v, _, w, cx| {
                    v.pointer_action(A::Pick(Picker::GitRevision(hash.clone())), w, cx)
                }),
            )
            .w_full()
            .h(px(24.))
            .pr(px(6.))
            .gap(px(8.))
            .flex_none()
            .when(g.selected == Some(i), |d| d.bg(tone(SELECTED)))
            .when(prefs.log_graph, |d| d.child(graph(r, &g.graph(cx)[pos])))
            .child(fitted(r.subject.clone(), false))
            .debug_selector(move || format!("log-commit-{i}"))
            .when(width > 570. && !r.refs.is_empty(), |d| {
                d.child(
                    icon(if r.refs.contains("tag: ") {
                        "tag"
                    } else {
                        "branch"
                    })
                    .size(px(13.))
                    .text_color(tone(WARNING)),
                )
                .child(
                    row()
                        .w(px(95.))
                        .flex_none()
                        .text_color(tone(MUTED))
                        .text_size(px(11.))
                        .child(fitted(r.refs.clone(), true)),
                )
            })
            .when(prefs.log_author, |d| {
                d.child(
                    row()
                        .w(px(76.))
                        .flex_none()
                        .child(fitted(r.author.clone(), false)),
                )
            })
            .when(prefs.log_date && width > 570., |d| {
                d.child(
                    row()
                        .w(px(129.))
                        .flex_none()
                        .child(fitted(r.date.clone(), false)),
                )
            })
            .map(|d| self.full_label(d, msg))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{Bounds, lane_center, point, px, size};

    #[test]
    fn lane_centers_follow_the_pixel_grid_at_both_display_scales() {
        let bounds = Bounds::new(point(px(10.), px(20.)), size(px(37.), px(24.)));
        for (scale, x) in [(1., 21.5), (2., 21.)] {
            assert_eq!(lane_center(bounds, 0, scale), point(px(x), px(32.)));
            assert_eq!(lane_center(bounds, 1, scale), point(px(x + 13.), px(32.)));
        }
    }
}
