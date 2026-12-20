use super::*;
impl Ide {
    pub(super) fn log_branches(&self, branch_width: f32, cx: &Cx) -> Div {
        let g = &self.vcs;
        let f = &g.filter;
        let q = g.branch_search.read(cx).value().to_lowercase();
        let mut list = col()
            .id("branches-list")
            .flex_1()
            .overflow_y_scroll()
            .py(px(6.))
            .px(px(8.))
            .child(
                click(
                    "head-branch",
                    A::Git(GitAction::Filter(git::Filter {
                        branch: "HEAD".into(),
                        ..Default::default()
                    })),
                    cx,
                )
                .pl(px(4.))
                .h(px(29.))
                .flex_none()
                .child(if branch_width < 202. {
                    "HEAD"
                } else {
                    "HEAD (Current Branch)"
                }),
            );
        let mut branches = g.repo.branches.clone();
        branches.sort_by_key(|b| *b != g.repo.branch);
        for (group, items) in [
            ("Local", &g.repo.locals),
            ("Remote", &g.repo.remotes),
            ("Tags", &g.repo.tags),
        ] {
            if items.is_empty() {
                continue;
            }
            list = list.child(
                row()
                    .h(px(22.))
                    .gap(px(6.))
                    .flex_none()
                    .pl(px(4.))
                    .text_color(tone(MUTED))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(group),
            );
            for b in branches
                .iter()
                .filter(|b| items.contains(*b) && b.to_lowercase().contains(&q))
            {
                let branch = b.clone();
                list = list.child(
                    click(
                        SharedString::from(format!("{group}-{b}")),
                        A::Git(GitAction::Filter(git::Filter {
                            branch: b.clone(),
                            ..Default::default()
                        })),
                        cx,
                    )
                    .flex_none()
                    .h(px(22.))
                    .pl(px(18.))
                    .pr(px(6.))
                    .gap(px(4.))
                    .when(f.branch == *b, |d| d.bg(tone(SELECTED)))
                    .child(
                        icon("tag")
                            .size(px(14.))
                            .text_color(tone(if self.branch == *b { WARNING } else { LINK })),
                    )
                    .child(fitted(b.clone(), true))
                    .map(|d| self.full_label(d, b.clone()))
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |v, _, w, cx| {
                            v.pointer_action(A::Pick(Picker::BranchActions(branch.clone())), w, cx)
                        }),
                    ),
                );
            }
        }
        col()
            .h_full()
            .flex_none()
            .w(px(branch_width))
            .border_r_1()
            .border_color(tone(LINE))
            .child(
                strip()
                    .px(px(3.))
                    .child(text_field(&g.branch_search).flex_1()),
            )
            .child(list)
    }
}
