use super::*;
mod folders;
pub(in crate::app) use folders::FolderMotion;
impl Ide {
    pub(super) fn project_panel(&self, w: &Window, cx: &Cx) -> Div {
        let header = strip()
            .child(heading("Project"))
            .child(spacer())
            .child(tool(
                "target",
                "Select Opened File",
                A::Explorer(ExplorerAction::Reveal),
                cx,
            ))
            .child(tool(
                "chevrons-up-down",
                "Collapse All",
                A::Explorer(ExplorerAction::Collapse),
                cx,
            ))
            .child(tool("new-file", "New File", A::Pick(Picker::NewFile), cx))
            .child(tool(
                "panel-left-close",
                "Hide Project",
                A::Panel(Panel::Files),
                cx,
            ));
        let list = col()
            .py(px(8.))
            .px(px(7.))
            .track_focus(&self.files.focus)
            .flex_1()
            .min_h_0();
        let count = self
            .files
            .motion
            .as_ref()
            .and_then(|m| m.outgoing.as_ref())
            .unwrap_or(&self.files.entries)
            .len();
        let scroll = &self.files.scroll;
        // Only use variable heights when the whole transition fits in the viewport.
        let fits = px(cx.global::<Preferences>().behavior.tree_height.into()) * count
            <= scroll.0.borrow().base_handle.bounds().size.height;
        let list = if self.files.motion.is_some() && fits {
            list.child(
                col()
                    .id("moving-files")
                    .flex_1()
                    .overflow_y_scroll()
                    .track_scroll(&scroll.0.borrow().base_handle)
                    .children(self.file_rows(0..count, true, w, cx)),
            )
        } else {
            list.child(
                uniform_list(
                    "files",
                    count,
                    cx.processor(|v, r, w, cx| v.file_rows(r, false, w, cx)),
                )
                .track_scroll(scroll.clone())
                .flex_1()
                .w_full(),
            )
        };
        panel().h_full().child(header).child(list)
    }
    fn file_rows(
        &self,
        range: std::ops::Range<usize>,
        slide: bool,
        w: &Window,
        cx: &Cx,
    ) -> Vec<AnyElement> {
        let mut rows = Vec::with_capacity(range.len());
        let motion = self.files.motion.as_ref();
        let prefs = &cx.global::<Preferences>().behavior;
        let height = f32::from(prefs.tree_height);
        let tree = motion
            .and_then(|m| m.outgoing.as_ref())
            .unwrap_or(&self.files.entries);
        let fraction = motion.map_or(1., |m| m.fraction(Instant::now()));
        let mut child = 0;
        for i in range {
            let (p, depth, folder) = &tree[i];
            let visible = if !slide {
                if motion.is_some_and(|m| m.affects(p, *depth)) {
                    fraction
                } else {
                    1.
                }
            } else if let Some(m) = motion.filter(|m| m.affects(p, *depth)) {
                let amount = m.visible(child, fraction);
                child += 1;
                if amount <= 0. {
                    continue;
                }
                amount
            } else {
                1.
            };
            let open = if motion.is_some_and(|m| m.rotating(p, *depth, tree.get(i + 1))) {
                fraction
            } else if self.files.dirs.contains(p) {
                1.
            } else {
                0.
            };
            let excluded = prefs.dim_excluded && project::excluded(p);
            let selected = matches!(&self.page,Page::File(path) if path==p);
            let color = if excluded { MUTED } else { INK };
            let action = if *folder {
                A::Explorer(ExplorerAction::Toggle(p.clone()))
            } else {
                A::Editor(EditorAction::Open(p.clone(), None))
            };
            let item = list_item(("file", i), action, cx)
                .h(px(height))
                .debug_selector(|| format!("file-{i}"))
                .flex_none()
                .w_full()
                .pl(px(4. + *depth as f32 * f32::from(prefs.tree_indent)))
                .gap(px(6.))
                .text_color(tone(color))
                .when(selected, |d| {
                    d.bg(tone(HOVER))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(tone(LINK))
                })
                .when(
                    self.files.focus.is_focused(w)
                        && self
                            .files
                            .entries
                            .get(self.files.index)
                            .is_some_and(|e| e.0 == *p),
                    |d| d.bg(tone(SELECTED)),
                )
                .when(*depth == 0, |d| d.font_weight(FontWeight::SEMIBOLD))
                .child(
                    row()
                        .size(px(15.))
                        .justify_center()
                        .flex_none()
                        .when(*folder, |d| {
                            d.child(icon("chevron-right").size(px(13.)).with_transformation(
                                Transformation::rotate(radians(std::f32::consts::FRAC_PI_2 * open)),
                            ))
                        }),
                )
                .when(prefs.tree_icons, |d| {
                    d.child(if *folder {
                        row().size(px(16.)).flex_none().child(
                            icon("folder").text_color(tone(if excluded { color } else { ICON })),
                        )
                    } else {
                        file_icon(p)
                    })
                })
                .pr(px(6.))
                .child(fitted(name(p), true))
                .map(|d| self.full_label(d, p.display().to_string()));
            rows.push(if visible < 1. {
                col()
                    .relative()
                    .flex_none()
                    .h(px(if slide { visible * height } else { height }))
                    .overflow_hidden()
                    .opacity(visible)
                    .child(item)
                    .child(div().absolute().inset_0().occlude())
                    .into_any_element()
            } else {
                item.into_any_element()
            });
        }
        rows
    }
}
