use super::*;

// Only defer a row change when the pointer's path intersects the open flyout.
fn toward_flyout(from: Point<Pixels>, to: Point<Pixels>, bounds: Bounds<Pixels>) -> bool {
    let edge = if from.x < bounds.left() {
        bounds.left()
    } else {
        bounds.right()
    };
    let dx = to.x - from.x;
    if dx == px(0.) {
        return false;
    }
    let scale = (edge - from.x) / dx;
    let y = from.y + (to.y - from.y) * scale;
    scale >= 1. && y >= bounds.top() - px(8.) && y <= bounds.bottom() + px(8.)
}

impl Ide {
    fn hover_branch(
        &mut self,
        i: usize,
        child: bool,
        reference: Option<&String>,
        position: Point<Pixels>,
        flyout: Option<Bounds<Pixels>>,
        cx: &mut Cx,
    ) {
        let menu = &mut self.picker.branches;
        let previous = menu.hovered.replace((i, child, position));
        if matches!(previous, Some((row, sub, _)) if (row, sub) == (i, child)) {
            return;
        }
        menu.hover += 1;
        if child {
            if let Some((_, index)) = &mut menu.submenu
                && *index != i
            {
                *index = i;
                cx.notify()
            }
            return;
        }
        if self.picker.selected == i && menu.submenu.is_some() {
            return;
        }
        let branch = reference.cloned();
        if let (Some((_, false, from)), Some(bounds)) = (previous, flyout)
            && toward_flyout(from, position, bounds)
        {
            let version = menu.hover;
            cx.spawn(async move |weak, cx| {
                Timer::after(Duration::from_millis(155)).await;
                let _ = weak.update(cx, |v, cx| {
                    if v.picker.branches.hover == version && v.picker.mode == Some(Picker::Branches)
                    {
                        v.select_hovered_branch(i, branch, cx);
                    }
                });
            })
            .detach();
        } else {
            self.select_hovered_branch(i, branch, cx);
        }
    }

    fn select_hovered_branch(&mut self, i: usize, branch: Option<String>, cx: &mut Cx) {
        self.picker.selected = i;
        if branch.is_some() || self.picker.branches.submenu.is_some() {
            self.picker.branches.set_submenu(branch);
        }
        cx.notify();
    }

    pub(super) fn branch_list(
        &self,
        rows: Rc<Vec<Entry>>,
        child: bool,
        limit: f32,
        flyout: Option<Bounds<Pixels>>,
        cx: &Cx,
    ) -> Stateful<Div> {
        let (scroll, selected) = if child {
            (
                &self.picker.branches.sub_scroll,
                self.picker.branches.submenu.as_ref().map_or(0, |(_, i)| *i),
            )
        } else {
            (&self.picker.results_scroll, self.picker.selected)
        };
        let list = col()
            .id(("branch-list", child as usize))
            .on_scroll_wheel(cx.listener(move |v, _, _, cx| {
                if !child
                    && (v.picker.branches.submenu.is_some() || v.picker.branches.hovered.is_some())
                {
                    v.picker.branches.reset();
                    cx.notify()
                }
            }));
        if rows.is_empty() {
            let msg = if !self.status.is_empty() {
                self.status.as_str()
            } else if matches!(self.picker.mode, Some(Picker::WorkingFiles(_)))
                && self.picker.branches.loading
            {
                "Reading changes…"
            } else if matches!(self.picker.mode, Some(Picker::WorkingFiles(_)))
                && self.picker.branches.files.is_empty()
            {
                "No tracked files differ"
            } else {
                "No matches"
            };
            return list.child(dim(msg.to_owned()).p(px(10.)));
        }
        let quick = quick_count(&rows);
        let count = visual_row(rows.len(), quick);
        let items = virtual_rows(
            ("branch-rows", child as usize),
            count,
            cx,
            move |v, pos, cx| {
                if pos == 0 && quick > 0 {
                    let mut bar = row().w_full().h(px(ROW)).flex_none().gap(px(4.));
                    for (i, e) in rows.iter().take(quick).enumerate() {
                        let shortcut = e.detail(cx);
                        let label = e.label.clone();
                        bar = bar.child(
                            row()
                                .id(("branch-quick", i))
                                .flex_1()
                                .h(px(26.))
                                .justify_center()
                                .gap(px(6.))
                                .rounded(px(7.))
                                .cursor_pointer()
                                .bg(tone(if i == selected { SELECTED } else { RAISED }))
                                .border_1()
                                .border_color(tone(EDGE))
                                .active(|d| d.opacity(0.7))
                                .child(
                                    icon(e.icon)
                                        .size(px(14.))
                                        .when(i == selected, |d| d.text_color(tone(INK))),
                                )
                                .child(label.clone())
                                .when(!shortcut.is_empty(), |d| {
                                    d.tooltip(move |w, cx| {
                                        Tooltip::new(format!("{label}   {shortcut}")).build(w, cx)
                                    })
                                })
                                .on_mouse_move(cx.listener(move |v, e: &MouseMoveEvent, _, cx| {
                                    v.hover_branch(i, false, None, e.position, flyout, cx)
                                }))
                                .on_click(cx.listener(move |v, _, w, cx| {
                                    cx.stop_propagation();
                                    v.branch_select(i, false, w, cx)
                                })),
                        );
                    }
                    return bar.into_any_element();
                }
                let i = pos + quick.saturating_sub(1);
                let e = &rows[i];
                let group = matches!(e.kind, Kind::Group(_));
                let branch = matches!(e.kind, Kind::Ref(_));
                let current = matches!(&e.kind,Kind::Ref(b) if b==&v.branch);
                let name = if let Kind::Group(g) = &e.kind {
                    if v.picker.branches.folded.contains(g) {
                        "chevron-right"
                    } else {
                        "chevron-down"
                    }
                } else {
                    e.icon
                };
                let detail = e.detail(cx);
                let reference = if let Kind::Ref(b) = &e.kind {
                    Some(b.clone())
                } else {
                    None
                };
                let selected = i == selected;
                let item = row()
                    .id(("ref-choice", i))
                    .debug_selector(|| format!("ref-{i}"))
                    .w_full()
                    .h(px(ROW))
                    .flex_none()
                    .gap(px(8.))
                    .px(px(9.))
                    .pl(px(9. + e.level as f32 * 14.))
                    .rounded(px(7.))
                    .cursor_pointer()
                    .when(e.line && i > 0 && !selected, |d| {
                        d.border_t_1().border_color(tone(EDGE)).rounded_none()
                    })
                    .when(selected, |d| d.bg(tone(SELECTED)))
                    .when(group && e.level == 0, |d| {
                        d.text_color(tone(MUTED)).font_weight(FontWeight::MEDIUM)
                    })
                    .map(|d| match &e.kind {
                        Kind::Action(A::Git(GitAction::CompareFile(path, _))) => {
                            d.child(file_icon(Path::new(path)))
                        }
                        _ => d.child(
                            icon(name)
                                .size(px(14.))
                                .when(current, |d| d.text_color(tone(WARNING))),
                        ),
                    })
                    .when(group && e.level > 0, |d| {
                        d.child(icon("folder").size(px(14.)))
                    })
                    .child(div().truncate().flex_1().child(e.label.clone()))
                    .when(!detail.is_empty(), |d| {
                        d.child(dim(detail).text_size(px(12.)).max_w(relative(0.35)))
                    })
                    .when(branch, |d| d.child(icon("chevron-right").size(px(12.))))
                    .on_mouse_move(cx.listener(move |v, e: &MouseMoveEvent, _, cx| {
                        v.hover_branch(i, child, reference.as_ref(), e.position, flyout, cx)
                    }))
                    .on_click(cx.listener(move |v, _, w, cx| {
                        cx.stop_propagation();
                        v.branch_select(i, child, w, cx)
                    }));
                item.into_any_element()
            },
        )
        .track_scroll(scroll.clone());
        list.h(px((count as f32 * ROW).min(limit))).child(items)
    }
}
