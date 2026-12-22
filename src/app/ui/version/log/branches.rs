use super::*;

impl Ide {
    pub(super) fn log_branches(&self, branch_width: f32, cx: &Cx) -> Div {
        let g = &self.vcs;
        let count = g.branch_rows(cx).len();
        let list = uniform_list(
            "branches-list",
            count,
            cx.processor(move |v, range: std::ops::Range<usize>, _, cx| {
                v.vcs.branch_rows(cx)[range]
                    .iter()
                    .map(|&entry| v.branch_row(entry, branch_width, cx))
                    .collect()
            }),
        )
        .flex_1()
        .w_full();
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

    fn branch_row(&self, entry: vcs::BranchRow, width: f32, cx: &Cx) -> AnyElement {
        let g = &self.vcs;
        let selected = &g.filter.branch;
        let item = match entry {
            vcs::BranchRow::Head => click("head-branch", branch_history("HEAD"), cx)
                .pl(px(4.))
                .when(selected == "HEAD", |d| d.bg(tone(SELECTED)))
                .child(if width < 202. {
                    "HEAD"
                } else {
                    "HEAD (Current Branch)"
                }),
            vcs::BranchRow::Group(group) => {
                return row()
                    .w_full()
                    .h(px(24.))
                    .pl(px(4.))
                    .text_color(tone(MUTED))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(match group {
                        vcs::RefGroup::Local => "Local",
                        vcs::RefGroup::Remote => "Remote",
                        vcs::RefGroup::Tags => "Tags",
                    })
                    .into_any_element();
            }
            vcs::BranchRow::Ref(group, i) => {
                let b = &group.items(&g.repo)[i];
                let branch = b.clone();
                let glyph = match group {
                    vcs::RefGroup::Local => "branch",
                    vcs::RefGroup::Remote => "globe",
                    vcs::RefGroup::Tags => "tag",
                };
                click(
                    SharedString::from(format!("{glyph}-{b}")),
                    branch_history(b),
                    cx,
                )
                .debug_selector(|| format!("log-branch-{b}"))
                .pl(px(18.))
                .pr(px(6.))
                .gap(px(4.))
                .when(selected == b, |d| d.bg(tone(SELECTED)))
                .child(
                    icon(glyph)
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
                )
            }
        };
        div()
            .w_full()
            .h(px(24.))
            .child(item.w_full().h(px(22.)))
            .into_any_element()
    }
}
