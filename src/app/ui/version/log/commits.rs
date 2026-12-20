use super::*;
fn graph(row: &git::Commit, lanes: &mut Vec<String>) -> Div {
    let lane = lanes
        .iter()
        .position(|v| v == &row.hash)
        .unwrap_or(lanes.len());
    let mut connections = vec![];
    for i in 0..lanes.len() {
        connections.push((i, 0, i, 12))
    }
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
    for (i, p) in lanes.iter().enumerate() {
        if row.parents.contains(p) {
            connections.push((lane, 12, i, 24));
        }
        if i < lane || i >= lane + inserted {
            connections.push((if i < lane { i } else { i - inserted + 1 }, 12, i, 24))
        }
    }
    let colors = [LANE1, LANE2, LANE3, LANE4, LANE5];
    let x = |lane: usize| px((lane * 13 + 11) as f32);
    let dot = if row.refs.is_empty() { 7. } else { 12. };
    div()
        .relative()
        .flex_none()
        .w(x(lanes.len().max(lane + 1)))
        .h(px(24.))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, w, _| {
                    for (a, y, b, z) in connections {
                        let mut path = PathBuilder::stroke(px(1.));
                        path.move_to(bounds.origin + point(x(a), px(y as f32)));
                        path.line_to(bounds.origin + point(x(b), px(z as f32)));
                        if let Ok(p) = path.build() {
                            w.paint_path(p, tone(colors[b % 5]));
                        }
                    }
                },
            )
            .size_full(),
        )
        .child(
            div()
                .absolute()
                .left(x(lane) - px(dot / 2.))
                .top(px(12. - dot / 2.))
                .size(px(dot))
                .rounded_full()
                .bg(tone(colors[lane % 5]))
                .when(dot > 8., |d| {
                    d.border_2()
                        .border_color(tone(colors[lane % 5]))
                        .bg(tone(BG))
                        .p(px(2.))
                        .child(div().size_full().rounded_full().bg(tone(colors[lane % 5])))
                }),
        )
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
                    "eye",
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
            let graph = graph(r, &mut lanes);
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
                    .child(graph)
                    .child(fitted(r.subject.clone(), false))
                    .when(width > 570. && !r.refs.is_empty(), |d| {
                        d.child(icon("tag").size(px(13.)).text_color(tone(WARNING)))
                            .child(
                                row()
                                    .w(px(95.))
                                    .flex_none()
                                    .text_color(tone(MUTED))
                                    .text_size(px(11.))
                                    .child(fitted(r.refs.clone(), true)),
                            )
                    })
                    .child(
                        row()
                            .w(px(76.))
                            .flex_none()
                            .child(fitted(r.author.clone(), false)),
                    )
                    .when(width > 570., |d| {
                        d.child(
                            row()
                                .w(px(129.))
                                .flex_none()
                                .child(fitted(r.date.clone(), false)),
                        )
                    })
                    .tooltip(move |w, cx| Tooltip::new(msg.clone()).build(w, cx)),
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
