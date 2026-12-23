use super::*;

#[derive(Clone)]
struct DragBlock(EntityId, usize, String);
impl Render for DragBlock {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .bg(tone(MENU))
            .rounded(px(7.))
            .shadow_md()
            .px(px(12.))
            .py(px(6.))
            .text_color(tone(INK))
            .max_w(px(280.))
            .truncate()
            .child(self.2.clone())
    }
}

impl Markdown {
    pub(super) fn block(&self, i: usize, w: &mut Window, cx: &mut ContextMd) -> Div {
        let shell = row()
            .w_full()
            // GPUI uses item heights alone to decide when a block has scrolled out.
            .when(i == 0, |row| {
                row.pt(px(if self.compact.get() { 20. } else { 44. }))
            })
            .justify_center()
            .whitespace_normal()
            .text_size(px(16.))
            .line_height(px(25.));
        let base = row()
            .w_full()
            .max_w(px(reading::WIDTH + 94.))
            .pr(px(if self.compact.get() { 12. } else { 42. }))
            .pl(px(4.))
            .items_start();
        let Some(block) = self.doc.blocks.get(i) else {
            // List padding is excluded from the scrollbar's reported height.
            return shell.pb(px(120.)).child(
                base.child(
                    div()
                        .id("new-paragraph")
                        .ml(px(48.))
                        .h(px(100.))
                        .flex_1()
                        .cursor_text()
                        .text_color(transparent_black())
                        .hover(|s| s.text_color(tone(MUTED)))
                        .child("Click to add a block")
                        .on_click(cx.listener(move |v, _, w, cx| v.insert(i - 1, w, cx))),
                ),
            );
        };
        let edit = self.editing.as_ref().filter(|e| e.index == i);
        let (font, height) = reading::type_size(block.kind, self.is_title(i), self.compact.get());
        let mut content = reading::line(block, font, height);
        if let Kind::Task(done) = block.kind {
            content = content
                .child(
                    row().h(px(height)).pr(px(10.)).child(
                        reading::check(done)
                            .debug_selector(|| format!("task-{i}"))
                            .cursor_pointer()
                            .on_click(cx.listener(move |v, _, w, cx| v.check(i, w, cx))),
                    ),
                )
                .when(done, |s| s.text_color(tone(MUTED)));
        }
        let body = div().min_w_0().flex_1().min_h(px(height));
        content = if let Some(e) = edit {
            content.child(
                body.when(block.kind.literal(), |d| {
                    d.bg(tone(RAISED))
                        .px(relative(0.035))
                        .py(px(17.))
                        .rounded(px(18.))
                        .font_family(Theme::global(cx).mono_font_family.clone())
                })
                .child(
                    Input::new(&e.input)
                        .appearance(false)
                        .bordered(false)
                        .focus_bordered(false)
                        .p_0()
                        .text_size(px(font))
                        .line_height(px(height)),
                ),
            )
        } else {
            let block_is_divider = block.kind == Kind::Divider;
            let item = body
                .id(("read", i))
                .debug_selector(|| format!("read-{i}"))
                .cursor_text()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|v, e: &MouseDownEvent, w, cx| {
                        v.selection.press(e.position, w, cx);
                        cx.notify();
                    }),
                )
                .on_click(cx.listener(move |v, _, w, cx| v.click(i, w, cx)));
            content.child(
                if block.body.is_empty() && !block.kind.literal() && !block_is_divider {
                    item.text_color(tone(MUTED)).child(if i == 0 {
                        "Click to write, or type '/' for commands"
                    } else {
                        ""
                    })
                } else {
                    item.child(w.with_id(("md-body", i), |w| {
                        let preview = Some(self.selection.preview(None, i, block, w));
                        if let Some(prepared) = self.prepared.get(block) {
                            prepared.render(block, preview, w, cx)
                        } else {
                            reading::body(block, preview, w, cx)
                        }
                    }))
                },
            )
        };
        let group = format!("md-{i}");
        let movable = block.kind != Kind::Metadata;
        let drag = DragBlock(cx.entity_id(), i, block.body.chars().take(40).collect());
        let action = |name| {
            row()
                .id((name, i))
                .debug_selector(|| format!("{name}-{i}"))
                .justify_center()
                .size(px(22.))
                .rounded(px(5.))
                .cursor_pointer()
                .hover(|s| s.bg(tone(HOVER)))
        };
        let controls =
            row()
                .flex_none()
                .w(px(48.))
                .mt(px((height - 22.) / 2.))
                .opacity(if edit.is_some() { 1. } else { 0. })
                .group_hover(group.clone(), |s| s.opacity(1.))
                .child(action("add").child(icon("plus")).on_click(cx.listener(
                    move |v, _, w, cx| {
                        v.insert(i, w, cx);
                        v.menu = Some(0);
                    },
                )))
                .child(
                    action("handle")
                        .child(icon(if movable { "grip" } else { "ellipsis" }))
                        .when(movable, |handle| {
                            handle
                                .cursor(CursorStyle::OpenHand)
                                .on_drag(drag, |drag, _, _, cx| cx.new(|_| drag.clone()))
                        })
                        .on_click(cx.listener(move |v, _, w, cx| {
                            v.edit(i, usize::MAX, w, cx);
                            v.menu = Some(0);
                        })),
                );
        let overlay = || div().absolute().left(px(52.));
        let row = base
            .id(("block", i))
            .debug_selector(|| format!("block-{i}"))
            .group(group)
            .mt(px(reading::gap(&self.doc.blocks, i)))
            .when(movable, |row| {
                row.drag_over::<DragBlock>(|s, _, _, _| s.bg(tone(SELECTION)))
                    .on_drop(cx.listener(move |v, drag: &DragBlock, w, cx| {
                        if drag.0 == cx.entity_id() {
                            v.reorder(drag.1, i, w, cx);
                        }
                    }))
            })
            .child(controls)
            .child(content)
            .when(edit.is_some() && self.menu.is_some(), |s| {
                s.child(overlay().top_full().child(self.popup(cx)))
            });
        shell.child(row.when(
            edit.is_some_and(|e| e.selected) && self.menu.is_none() && !block.kind.literal(),
            |s| s.child(overlay().top(px(-3.)).child(self.format_bar(cx))),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{Markdown, code_input};

    #[gpui::test]
    fn editing_empty_frontmatter_keeps_both_fences(cx: &mut gpui::TestAppContext) {
        cx.update(gpui_component::init);
        let mut document = None;
        let (_root, cx) = cx.add_window_view(|w, cx| {
            let raw = code_input("markdown", "---\n---\n# Title".into(), w, cx);
            let doc = Markdown::new(raw, cx);
            document = Some(doc.clone());
            let weak = doc.downgrade();
            cx.intercept_keystrokes(move |ev, w, cx| {
                if weak
                    .update(cx, |v, cx| v.key(&ev.keystroke, w, cx))
                    .unwrap_or(false)
                {
                    cx.stop_propagation();
                    w.prevent_default();
                }
            })
            .detach();
            gpui_component::Root::new(doc, w, cx)
        });
        cx.run_until_parked();
        let panel = cx.debug_bounds("metadata").unwrap();
        cx.simulate_click(panel.center(), gpui::Modifiers::default());
        cx.run_until_parked();
        cx.simulate_input("title: Test");
        cx.simulate_keystrokes("enter");
        cx.simulate_input("draft: true");
        cx.run_until_parked();
        cx.update(|_, cx| {
            let doc = document.as_ref().unwrap().read(cx);
            assert!(doc.is_title(1));
            assert_eq!(
                doc.raw.read(cx).value().as_str(),
                "---\ntitle: Test\ndraft: true\n---\n# Title"
            );
        });
    }
}
