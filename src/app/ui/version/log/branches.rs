use super::*;
impl Ide {
    pub(super) fn log_branches(&self, branch_width: f32, cx: &Cx) -> Div {
        let g = &self.vcs;
        let list = virtual_rows(
            "branches-list",
            g.branch_rows(cx).len() + 1,
            cx,
            move |v, pos, cx| {
                if pos == 0 {
                    return click(
                        "head-branch",
                        A::Git(GitAction::Filter(git::Filter {
                            branch: "HEAD".into(),
                            ..Default::default()
                        })),
                        cx,
                    )
                    .pl(px(4.))
                    .w_full()
                    .h(px(22.))
                    .flex_none()
                    .child(if branch_width < 202. {
                        "HEAD"
                    } else {
                        "HEAD (Current Branch)"
                    })
                    .into_any_element();
                }
                let (group, index) = v.vcs.branch_rows(cx)[pos - 1];
                let Some(index) = index else {
                    return row()
                        .w_full()
                        .h(px(22.))
                        .pl(px(4.))
                        .text_color(tone(MUTED))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(group)
                        .into_any_element();
                };
                let repo = &v.vcs.repo;
                let (refs, glyph) = match group {
                    "Local" => (&repo.locals, "branch"),
                    "Remote" => (&repo.remotes, "globe"),
                    _ => (&repo.tags, "tag"),
                };
                let b = &refs[index];
                let branch = b.clone();
                click(
                    SharedString::from(format!("{group}-{b}")),
                    A::Git(GitAction::Filter(git::Filter {
                        branch: b.clone(),
                        ..Default::default()
                    })),
                    cx,
                )
                .flex_none()
                .w_full()
                .h(px(22.))
                .pl(px(18.))
                .pr(px(6.))
                .gap(px(4.))
                .when(v.vcs.filter.branch == *b, |d| d.bg(tone(SELECTED)))
                .child(
                    icon(glyph)
                        .size(px(14.))
                        .text_color(tone(if v.branch == *b { WARNING } else { LINK })),
                )
                .child(fitted(b.clone(), true))
                .map(|d| v.full_label(d, b.clone()))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |v, _, w, cx| {
                        v.pointer_action(A::Pick(Picker::BranchActions(branch.clone())), w, cx)
                    }),
                )
                .into_any_element()
            },
        );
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
            .child(col().flex_1().py(px(6.)).px(px(8.)).child(list))
    }
}
