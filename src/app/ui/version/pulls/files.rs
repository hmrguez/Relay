use super::*;
impl Ide {
    pub(super) fn pull_files(&self, r: &Review, cx: &Cx) -> Div {
        let p = &self.vcs.pulls;
        let list = uniform_list(
            "pr-files",
            r.files.len(),
            cx.processor(|v, range: std::ops::Range<usize>, _, cx| {
                range.filter_map(|i| v.pull_file_row(i, cx)).collect()
            }),
        )
        .track_scroll(p.file_scroll.clone())
        .w_full()
        .flex_1();
        col().flex_1().p(px(6.)).child(list).child(
            row()
                .h(px(32.))
                .gap(px(5.))
                .px(px(5.))
                .child(
                    dim(format!("{} / {} viewed", p.viewed.len(), r.files.len()))
                        .text_size(px(12.)),
                )
                .child(spacer())
                .child(keycap("J"))
                .child(keycap("K"))
                .child(dim("Hunks").text_size(px(12.))),
        )
    }
    fn pull_file_row(&self, i: usize, cx: &Cx) -> Option<Stateful<Div>> {
        let p = &self.vcs.pulls;
        let r = p.review.as_ref()?;
        let file = r.files.get(i)?;
        let path = Path::new(&file.filename);
        let viewed = p.viewed.contains(&i);
        let active = self.page == Page::Review
            && self.vcs.pull_source().is_some()
            && self.vcs.diff.path == file.filename;
        let comments = r
            .discussion
            .review_threads
            .iter()
            .filter(|t| t.path == file.filename)
            .count();
        let label = match &file.previous_filename {
            Some(old) => format!("{} → {}", old, file.filename),
            None => format!("{} · {}", file.filename, file.status),
        };
        let details = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map_or_else(
                || file.status.clone(),
                |d| format!("{}  ·  {}", d.display(), file.status),
            );
        Some(
            self.full_label(
                list_item(("pr-file", i), pr(P::File(i)), cx)
                    .debug_selector(move || format!("pr-file-{i}"))
                    .h(px(47.))
                    .w_full()
                    .px(px(5.))
                    .gap(px(6.))
                    .when(active, |d| d.bg(tone(SELECTED)))
                    .child(
                        click(("viewed", i), pr(P::Viewed(i)), cx)
                            .justify_center()
                            .size(px(17.))
                            .flex_none()
                            .child(
                                row()
                                    .size(px(14.))
                                    .rounded(px(4.))
                                    .border_1()
                                    .border_color(tone(if viewed { SUCCESS } else { ICON }))
                                    .when(viewed, |d| {
                                        d.child(
                                            icon("check").size(px(12.)).text_color(tone(SUCCESS)),
                                        )
                                    }),
                            )
                            .tooltip(|w, cx| Tooltip::new("Mark as viewed locally").build(w, cx)),
                    )
                    .child(file_icon(path))
                    .child(
                        col()
                            .flex_1()
                            .when(viewed, |d| d.opacity(0.6))
                            .child(row().child(fitted(name(path), true)))
                            .child(dim(details).text_size(px(11.))),
                    )
                    .when(comments > 0, |d| {
                        d.child(icon("messages").size(px(13.)).text_color(tone(LINK)))
                    })
                    .child(
                        row()
                            .text_size(px(11.))
                            .gap(px(4.))
                            .flex_none()
                            .when(file.additions > 0, |d| {
                                d.child(
                                    div()
                                        .text_color(tone(SUCCESS))
                                        .child(format!("+{}", file.additions)),
                                )
                            })
                            .when(file.deletions > 0, |d| {
                                d.child(
                                    div()
                                        .text_color(tone(DANGER))
                                        .child(format!("−{}", file.deletions)),
                                )
                            }),
                    ),
                label,
            ),
        )
    }
}
