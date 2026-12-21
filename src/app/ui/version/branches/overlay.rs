use super::*;
impl Ide {
    pub(in crate::app::ui) fn branch_overlay(&self, mode: &Picker, w: &Window, cx: &Cx) -> Div {
        let size = w.viewport_size();
        let width = f32::from(size.width);
        let height = f32::from(size.height);
        let anchor = self
            .picker
            .anchor
            .unwrap_or(self.picker.branches.anchor.get());
        let left = menu_left(f32::from(anchor.x), width);
        let y = f32::from(anchor.y).max(43.);
        let title = match mode {
            Picker::NewBranch => Some("New Branch".to_owned()),
            Picker::BranchPrompt(p) => Some(p.title()),
            Picker::WorkingFiles(b) => Some(format!("Changes since {b}")),
            Picker::BranchActions(b) => Some(b.clone()),
            _ => None,
        };
        let prompt = matches!(mode, Picker::BranchPrompt(_) | Picker::NewBranch);
        let head = if title.is_some() { 72. } else { 44. };
        let rows = if prompt {
            Rc::default()
        } else {
            self.branch_rows(cx)
        };
        let quick = quick_count(&rows);
        let limit = (height - 66. - head).min(ROW * 25.);
        let top = y
            .min(
                height
                    - head
                    - (if prompt {
                        0.
                    } else {
                        (visual_row(rows.len(), quick).max(1) as f32 * ROW).min(limit)
                    })
                    - 16.,
            )
            .max(8.);
        let menu = || {
            col()
                .bg(tone(MENU))
                .rounded(px(12.))
                .border_1()
                .border_color(tone(EDGE))
                .shadow_lg()
                .overflow_hidden()
                .occlude()
                .p(px(5.))
        };
        let flyout = self.picker.branches.submenu.as_ref().map(|(b, _)| {
            let items = actions(&self.vcs.repo, b);
            let h = (items.len() as f32 * ROW + 12.).min(height - 16.);
            let x = if left + WIDTH + SUB + 8. <= width {
                left + WIDTH - 2.
            } else {
                (left - SUB + 2.).max(8.)
            };
            let row_y = top
                + head
                + ROW * visual_row(self.picker.selected, quick) as f32
                + f32::from(self.picker.results_scroll.0.borrow().base_handle.offset().y);
            let y = row_y.clamp(8., height - h - 8.);
            (
                items,
                Bounds::new(point(px(x), px(y)), gpui::size(px(SUB), px(h))),
            )
        });
        let mut main = menu()
            .w(px(WIDTH))
            .when_some(title, |d, title| {
                d.child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title)
                        .truncate()
                        .px(px(8.))
                        .py(px(5.)),
                )
            })
            .child(
                row()
                    .h(px(36.))
                    .flex_none()
                    .gap(px(7.))
                    .px(px(9.))
                    .mb(px(4.))
                    .border_b_1()
                    .border_color(tone(EDGE))
                    .child(
                        icon(if prompt {
                            action_icons::picker(mode)
                        } else {
                            "search"
                        })
                        .size(px(14.)),
                    )
                    .child(
                        div().flex_1().child(
                            Input::new(&self.picker.filter)
                                .appearance(false)
                                .bordered(false)
                                .text_size(px(13.)),
                        ),
                    )
                    .when(prompt, |d| d.child(keycap("↵"))),
            );
        if !prompt {
            main = main.child(self.branch_list(
                rows,
                false,
                limit,
                flyout.as_ref().map(|(_, bounds)| *bounds),
                cx,
            ));
        }
        let mut overlay = div()
            .absolute()
            .inset_0()
            .occlude()
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|v, _, w, cx| {
                            cx.stop_propagation();
                            v.dismiss_branches(w, cx)
                        }),
                    )
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|v, _, w, cx| {
                            cx.stop_propagation();
                            v.dismiss_branches(w, cx)
                        }),
                    ),
            )
            .child(div().absolute().left(px(left)).top(px(top)).child(appear(
                cx,
                "branch-menu",
                main,
            )));
        if let Some((items, bounds)) = flyout {
            let actions = menu().w(px(SUB)).child(self.branch_list(
                Rc::new(items),
                true,
                f32::from(bounds.size.height) - 12.,
                None,
                cx,
            ));
            overlay = overlay.child(
                div()
                    .absolute()
                    .left(bounds.left())
                    .top(bounds.top())
                    .child(actions),
            );
        }
        overlay
    }
}
