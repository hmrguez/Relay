use super::*;
impl Ide {
    pub(in crate::app::ui) fn objects(&self, s: &sources::Source, cx: &Cx) -> Div {
        let prefix = &self.data.prefix;
        let mut bar = strip().child(icon("bucket")).child(
            click(
                "root-prefix",
                A::Data(SourceAction::Folder(s.mode.clone())),
                cx,
            )
            .h(px(26.))
            .child(div().truncate().child(s.database.clone())),
        );
        if prefix != &s.mode {
            let up = prefix
                .trim_end_matches('/')
                .rsplit_once('/')
                .map_or("", |(parent, _)| &prefix[..parent.len() + 1]);
            let up = if up.starts_with(&s.mode) { up } else { &s.mode };
            bar = bar
                .child(icon("chevron-right").size(px(12.)))
                .child(dim(prefix.clone()))
                .child(tool(
                    "arrow-up",
                    "Parent folder",
                    A::Data(SourceAction::Folder(up.into())),
                    cx,
                ));
        }
        let items = &self.data.listing.items;
        let mut list = col().flex_1().p(px(8.));
        let more = self.data.listing.next.is_some();
        let count = items.len();
        if count > 0 || more {
            let bucket = s.database.clone();
            list = list.child(virtual_rows(
                "objects",
                count + more as usize,
                cx,
                move |v, i, cx| {
                    if i == count {
                        return button(
                            "more-objects",
                            "Load more",
                            A::Data(SourceAction::More),
                            cx,
                        )
                        .w_full()
                        .h(px(38.));
                    }
                    let prefix = &v.data.prefix;
                    let (key, size, folder) = &v.data.listing.items[i];
                    let is_folder = *folder;
                    let uri = format!("s3://{}/{}", bucket, key);
                    let name = key
                        .strip_prefix(prefix)
                        .unwrap_or(key)
                        .trim_end_matches('/')
                        .to_owned();
                    let action = if *folder {
                        SourceAction::Folder(key.clone())
                    } else {
                        SourceAction::Download(key.clone())
                    };
                    click(("object", i), A::Data(action), cx)
                        .w_full()
                        .h(px(38.))
                        .px(px(10.))
                        .gap(px(10.))
                        .flex_none()
                        .child(if *folder {
                            row().child(icon("folder").text_color(tone(WARNING)))
                        } else {
                            file_icon(Path::new(&name))
                        })
                        .child(div().truncate().flex_1().child(name))
                        .child(dim(size.clone()).text_size(px(12.)))
                        .child(
                            keyboard_control(row().id(("copy-uri", i)))
                                .size(px(26.))
                                .justify_center()
                                .rounded(px(7.))
                                .hover(|d| d.bg(tone(SELECTED)))
                                .child(icon("copy"))
                                .tooltip(|w, cx| Tooltip::new("Copy S3 URI").build(w, cx))
                                .on_click(cx.listener(move |v, _, _, cx| {
                                    cx.stop_propagation();
                                    cx.write_to_clipboard(ClipboardItem::new_string(uri.clone()));
                                    v.status = "S3 URI copied".into();
                                    cx.notify()
                                })),
                        )
                        .child(icon(if *folder {
                            "chevron-right"
                        } else {
                            "arrow-down"
                        }))
                        .tooltip(move |w, cx| {
                            Tooltip::new(if is_folder {
                                "Open folder"
                            } else {
                                "Download object"
                            })
                            .build(w, cx)
                        })
                },
            ));
        }
        if items.is_empty() {
            list = list.child(
                div()
                    .whitespace_normal()
                    .p(px(12.))
                    .text_color(tone(MUTED))
                    .child(if self.data.feedback.is_empty() {
                        "This folder is empty".into()
                    } else {
                        self.data.feedback.clone()
                    }),
            );
        }
        panel()
            .flex_1()
            .child(
                bar.child(spacer())
                    .child(tool(
                        "refresh",
                        "Reload objects",
                        A::Data(SourceAction::Refresh),
                        cx,
                    ))
                    .child(tool(
                        "upload",
                        "Upload object",
                        A::Data(SourceAction::Upload),
                        cx,
                    )),
            )
            .child(
                row()
                    .px(px(16.))
                    .h(px(34.))
                    .flex_none()
                    .gap(px(8.))
                    .bg(tone(RAISED))
                    .child(heading("Objects"))
                    .child(dim(items.len().to_string()))
                    .child(spacer())
                    .child(dim("Size"))
                    .child(div().w(px(64.))),
            )
            .child(list)
    }
}
