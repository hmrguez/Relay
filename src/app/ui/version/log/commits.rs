use super::*;

const STROKE: Pixels = px(1.);

fn lane_x(lane: usize) -> Pixels {
    px((lane * 13 + 11) as f32)
}

fn lane_center(bounds: Bounds<Pixels>, lane: usize, scale: f32) -> Point<Pixels> {
    // Snap the stroke's left edge, then use its exact center for both paths and dots.
    let left = bounds.left() + lane_x(lane) - STROKE / 2.;
    point(
        (left * scale).round() / scale + STROKE / 2.,
        bounds.center().y,
    )
}

fn graph(row: &git::Commit, lanes: &mut Vec<String>) -> Canvas<()> {
    let lane = lanes
        .iter()
        .position(|v| v == &row.hash)
        .unwrap_or(lanes.len());
    let incoming = lanes.len();
    if lane < lanes.len() {
        lanes.remove(lane);
    }
    let mut inserted = 0;
    for parent in &row.parents {
        if !lanes.contains(parent) {
            lanes.insert(lane + inserted, parent.clone());
            inserted += 1;
        }
    }
    let mut outgoing = vec![];
    for (i, p) in lanes.iter().enumerate() {
        if row.parents.contains(p) {
            outgoing.push((lane, i));
        }
        if i < lane || i >= lane + inserted {
            outgoing.push((if i < lane { i } else { i - inserted + 1 }, i))
        }
    }
    let colors = [LANE1, LANE2, LANE3, LANE4, LANE5];
    let has_refs = !row.refs.is_empty();
    canvas(
        |_, _, _| (),
        move |bounds, _, w, _| {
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
            for i in 0..incoming {
                let mid = center(i);
                connect(point(mid.x, bounds.top()), mid, i);
            }
            for (a, b) in outgoing {
                connect(center(a), point(center(b).x, bounds.bottom()), b);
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
    .w(lane_x(lanes.len().max(lane + 1)))
    .h_full()
}

impl Ide {
    pub(super) fn log_commits(&self, width: f32, cx: &Cx) -> Div {
        let g = &self.vcs;
        let f = &g.filter;
        let mut tools = strip()
            .px(px(3.))
            .gap(px(5.))
            .child(text_field(&g.search).w(px(185.)).min_w(px(90.)));
        for label in ["Branch", "User", "Date"] {
            tools = tools.child(
                click(label, A::Pick(Picker::GitFilter(label)), cx)
                    .flex_none()
                    .gap(px(3.))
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
        let mut list = col()
            .id("log-list")
            .track_scroll(&g.log_scroll)
            .flex_1()
            .overflow_y_scroll()
            .px(px(4.))
            .bg(tone(BG));
        let mut lanes = vec![];
        let matches = g.matching(cx);
        if matches.is_empty() {
            list = list.child(
                dim(if g.error.is_empty() {
                    "No commits".into()
                } else {
                    g.error.clone()
                })
                .p(px(10.)),
            )
        }
        for i in matches {
            let r = &g.log[i];
            let hash = r.hash.clone();
            let msg = format!(
                "{}  {}  {}  {}  {}",
                hash, r.subject, r.author, r.date, r.refs
            );
            let prefs = &cx.global::<Preferences>().behavior;
            list = list.child(
                list_item(("commit-row", i), A::Git(GitAction::Select(i)), cx)
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |v, _, w, cx| {
                            v.pointer_action(A::Pick(Picker::GitRevision(hash.clone())), w, cx)
                        }),
                    )
                    .h(px(24.))
                    .pr(px(6.))
                    .gap(px(8.))
                    .flex_none()
                    .when(g.selected == Some(i), |d| d.bg(tone(SELECTED)))
                    .when(prefs.log_graph, |d| d.child(graph(r, &mut lanes)))
                    .child(fitted(r.subject.clone(), false))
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
                    .map(|d| self.full_label(d, msg)),
            );
        }
        if g.log.len() >= f.limit.max(500) {
            list = list.child(
                click("older", A::Git(GitAction::More), cx)
                    .h(px(31.))
                    .flex_none()
                    .child("Load Older Commits…"),
            )
        }
        col()
            .flex_1()
            .h_full()
            .overflow_hidden()
            .child(tools)
            .child(list)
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
