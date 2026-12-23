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
            let mut files = col().id("log-files").overflow_y_scroll().flex_1().p(px(6.));
            let mut folder = String::new();
            for (i, c) in g.files.iter().enumerate() {
                let p = Path::new(&c.path);
                let dir = p.parent().unwrap_or(Path::new("")).display().to_string();
                if folder != dir {
                    folder = dir;
                    files = files.child(
                        row()
                            .h(px(22.))
                            .flex_none()
                            .gap(px(4.))
                            .text_color(tone(MUTED))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(folder_icon(Path::new(&folder)))
                            .child(fitted(folder.clone(), true)),
                    )
                }
                files = files.child(
                    click(
                        ("logfile", i),
                        A::Git(GitAction::Diff(c.path.clone(), Some(r.hash.clone()))),
                        cx,
                    )
                    .h(px(22.))
                    .pl(px(if folder.is_empty() { 0. } else { 19. }))
                    .flex_none()
                    .gap(px(5.))
                    .when(self.page == Page::Review && g.diff.path == c.path, |d| {
                        d.bg(tone(HOVER))
                    })
                    .child(file_icon(p))
                    .child(fitted(name(p), true).text_color(tone(color(&c.code))))
                    .map(|d| self.full_label(d, c.path.clone())),
                );
            }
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
                        .when(
                            cx.global::<Preferences>()
                                .behavior
                                .range_enabled(&git::review::Range::Commit(r.hash.clone())),
                            |d| {
                                d.child(
                                    click(
                                        "commit-groups",
                                        A::Git(GitAction::ReviewRange(git::review::Range::Commit(
                                            r.hash.clone(),
                                        ))),
                                        cx,
                                    )
                                    .debug_selector(|| "commit-groups".into())
                                    .px(px(6.))
                                    .text_color(tone(LINK))
                                    .child("Groups"),
                                )
                            },
                        )
                        .child(tool(
                            "copy",
                            "Copy Revision Number",
                            A::Git(GitAction::Copy(r.hash.clone())),
                            cx,
                        ))
                        .child(tool(
                            "git-log",
                            "History Up to Here",
                            A::Git(GitAction::Filter(git::Filter {
                                branch: r.hash.clone(),
                                ..Default::default()
                            })),
                            cx,
                        )),
                )
                .child(files)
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
