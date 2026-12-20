use super::*;
pub(super) fn check(on: bool) -> Div {
    row()
        .justify_center()
        .size(px(15.))
        .flex_none()
        .rounded(px(5.))
        .border_1()
        .border_color(tone(if on { ACCENT } else { CHECK_EDGE }))
        .bg(tone(if on { ACCENT } else { LINE }))
        .when(on, |d| {
            d.child(icon("check").size(px(13.)).text_color(tone(ON_ACCENT)))
        })
}
impl Ide {
    pub(super) fn commit_changes(&self, cx: &Cx) -> Stateful<Div> {
        let g = &self.vcs;
        let mut list = col().id("changes").overflow_y_scroll().flex_1().px(px(7.));
        for new in [false, true] {
            let files: Vec<_> = g
                .repo
                .changes
                .iter()
                .enumerate()
                .filter(|(_, r)| (r.code == "??") == new)
                .collect();
            if new && files.is_empty() {
                continue;
            }
            let folded = g.folded[new as usize];
            let checked = files.iter().all(|(_, r)| g.checked.contains(&r.path));
            let label = if new { "Untracked" } else { "Changes" };
            list = list.child(
                click(label, A::Git(GitAction::Fold(new)), cx)
                    .gap(px(4.))
                    .h(px(28.))
                    .flex_none()
                    .bg(tone(RAISED))
                    .px(px(6.))
                    .gap(px(7.))
                    .child(
                        icon(if folded {
                            "chevron-right"
                        } else {
                            "chevron-down"
                        })
                        .size(px(14.))
                        .when(files.is_empty(), |d| d.invisible()),
                    )
                    .when(!files.is_empty(), |d| {
                        d.child(
                            click(
                                if new { "new-check" } else { "tracked-check" },
                                A::Git(GitAction::Group(new)),
                                cx,
                            )
                            .child(check(checked)),
                        )
                    })
                    .child(heading(label))
                    .when(!files.is_empty(), |d| d.child(dim(files.len().to_string()))),
            );
            if folded {
                continue;
            }
            for (i, c) in files {
                let p = Path::new(&c.path);
                let active =
                    g.diff.path == c.path && self.page == Page::Review && g.revision.is_none();
                let op = if c.code.starts_with(' ') || new {
                    Op::Stage(c.path.clone())
                } else {
                    Op::Unstage(c.path.clone())
                };
                let title = op.label();
                list = list.child(
                    click(
                        ("change", i),
                        A::Git(GitAction::Diff(c.path.clone(), None)),
                        cx,
                    )
                    .h(px(29.))
                    .flex_none()
                    .pl(px(17.))
                    .gap(px(5.))
                    .group("change")
                    .when(active, |d| d.bg(tone(SELECTED)))
                    .child(
                        click(("check", i), A::Git(GitAction::Check(c.path.clone())), cx)
                            .child(check(g.checked.contains(&c.path))),
                    )
                    .child(file_icon(p))
                    .child(
                        div()
                            .truncate()
                            .text_color(tone(color(&c.code)))
                            .child(name(p)),
                    )
                    .child(dim(p.parent().unwrap_or(Path::new("")).display().to_string()).flex_1())
                    .child(
                        click(("stage", i), A::Git(GitAction::Execute(op)), cx)
                            .child(icon(if c.code.starts_with(' ') || new {
                                "plus"
                            } else {
                                "minus"
                            }))
                            .invisible()
                            .group_hover("change", |d| d.visible())
                            .tooltip(move |w, cx| Tooltip::new(title.clone()).build(w, cx)),
                    ),
                );
            }
        }
        list
    }
}
