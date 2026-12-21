use super::*;
impl Ide {
    pub(super) fn commit_details(&self, detail_width: f32, cx: &Cx) -> Div {
        let g = &self.vcs;
        let mut details = col()
            .w(px(detail_width))
            .h_full()
            .flex_none()
            .border_l_1()
            .border_color(tone(LINE));
        if let Some(r) = g.current() {
            let mut rows = vec![];
            let mut folder = Path::new("");
            for (i, c) in g.files.iter().enumerate() {
                let dir = Path::new(&c.path).parent().unwrap_or(Path::new(""));
                if folder != dir {
                    folder = dir;
                    rows.push((i, true));
                }
                rows.push((i, false));
            }
            let hash = r.hash.clone();
            let files = virtual_rows("log-files", rows.len(), cx, move |v, pos, cx| {
                let (i, header) = rows[pos];
                let g = &v.vcs;
                let c = &g.files[i];
                let p = Path::new(&c.path);
                let folder = p.parent().unwrap_or(Path::new(""));
                if header {
                    return row()
                        .w_full()
                        .h(px(22.))
                        .gap(px(4.))
                        .text_color(tone(MUTED))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(icon("folder"))
                        .child(fitted(folder.display().to_string(), true))
                        .into_any_element();
                }
                click(
                    ("logfile", i),
                    A::Git(GitAction::Diff(c.path.clone(), Some(hash.clone()))),
                    cx,
                )
                .w_full()
                .h(px(22.))
                .pl(px(if folder.as_os_str().is_empty() {
                    0.
                } else {
                    19.
                }))
                .flex_none()
                .gap(px(5.))
                .when(v.page == Page::Review && g.diff.path == c.path, |d| {
                    d.bg(tone(HOVER))
                })
                .child(file_icon(p))
                .child(fitted(name(p), true).text_color(tone(color(&c.code))))
                .map(|d| v.full_label(d, c.path.clone()))
                .into_any_element()
            });
            details = details
                .child(
                    strip()
                        .border_0()
                        .when_some(g.files.first(), |d, c| {
                            d.child(tool(
                                "review",
                                "Show Repository Diff",
                                A::Git(GitAction::Diff(c.path.clone(), Some(r.hash.clone()))),
                                cx,
                            ))
                        })
                        .child(tool(
                            "copy",
                            "Copy Revision Number",
                            A::Git(GitAction::Copy(r.hash.clone())),
                            cx,
                        ))
                        .child(tool(
                            "history",
                            "History Up to Here",
                            A::Git(GitAction::Filter(git::Filter {
                                branch: r.hash.clone(),
                                ..Default::default()
                            })),
                            cx,
                        )),
                )
                .child(col().flex_1().p(px(6.)).child(files))
                .child(
                    col()
                        .id("log-detail")
                        .overflow_y_scroll()
                        .h(relative(0.31))
                        .border_t_1()
                        .border_color(tone(LINE))
                        .p(px(12.))
                        .whitespace_normal()
                        .gap(px(7.))
                        .child(
                            div()
                                .font_family(Theme::global(cx).mono_font_family.clone())
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(r.subject.clone()),
                        )
                        .child(
                            div()
                                .text_color(tone(ICON))
                                .child(format!("{} {}", &r.hash[..8], r.author))
                                .flex_none(),
                        )
                        .child(r.date.clone())
                        .child(r.body.clone()),
                )
        } else {
            details = details.child(
                col().flex_1().justify_center().items_center().child(
                    div()
                        .text_color(tone(MUTED))
                        .text_size(px(12.))
                        .px(px(10.))
                        .whitespace_normal()
                        .text_center()
                        .child("Select a commit"),
                ),
            )
        }
        details
    }
}
