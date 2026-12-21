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
    pub(super) fn commit_changes(&self, compact: bool, cx: &Cx) -> Div {
        let g = &self.vcs;
        enum Row {
            Group(bool, usize, bool),
            File(usize),
        }
        let mut rows = vec![];
        for new in [false, true] {
            let start = rows.len();
            let mut count = 0;
            let mut checked = true;
            for (i, c) in g
                .repo
                .changes
                .iter()
                .enumerate()
                .filter(|(_, r)| (r.code == "??") == new)
            {
                count += 1;
                checked &= g.checked.contains(&c.path);
                if !g.folded[new as usize] {
                    rows.push(Row::File(i));
                }
            }
            if !new || count > 0 {
                rows.insert(start, Row::Group(new, count, checked));
            }
        }
        let height = px(if compact { 22. } else { 29. });
        let list = virtual_rows("changes", rows.len(), cx, move |v, pos, cx| {
            let g = &v.vcs;
            match rows[pos] {
                Row::Group(new, count, checked) => {
                    let label = if new { "Untracked" } else { "Changes" };
                    let folded = g.folded[new as usize];
                    click(label, A::Git(GitAction::Fold(new)), cx)
                        .w_full()
                        .h(height)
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
                            .when(count == 0, |d| d.invisible()),
                        )
                        .when(count > 0, |d| {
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
                        .when(count > 0, |d| d.child(dim(count.to_string())))
                }
                Row::File(i) => {
                    let c = &g.repo.changes[i];
                    let new = c.code == "??";
                    let p = Path::new(&c.path);
                    let active =
                        g.diff.path == c.path && v.page == Page::Review && g.revision.is_none();
                    let op = if c.code.starts_with(' ') || new {
                        Op::Stage(c.path.clone())
                    } else {
                        Op::Unstage(c.path.clone())
                    };
                    let title = op.label();
                    click(
                        ("change", i),
                        A::Git(GitAction::Diff(c.path.clone(), None)),
                        cx,
                    )
                    .w_full()
                    .h(height)
                    .flex_none()
                    .pl(px(27.))
                    .pr(px(6.))
                    .gap(px(5.))
                    .group("change")
                    .when(active, |d| d.bg(tone(SELECTED)))
                    .child(
                        click(("check", i), A::Git(GitAction::Check(c.path.clone())), cx)
                            .flex_none()
                            .child(check(g.checked.contains(&c.path))),
                    )
                    .child(file_icon(p))
                    .child(file_label(p).text_color(tone(color(&c.code))))
                    .map(|d| v.full_label(d, c.path.clone()))
                    .child(
                        click(("stage", i), A::Git(GitAction::Execute(op)), cx)
                            .flex_none()
                            .child(icon(if c.code.starts_with(' ') || new {
                                "plus"
                            } else {
                                "minus"
                            }))
                            .invisible()
                            .group_hover("change", |d| d.visible())
                            .tooltip(move |w, cx| Tooltip::new(title.clone()).build(w, cx)),
                    )
                }
            }
        });
        col().flex_1().px(px(7.)).child(list)
    }
}
