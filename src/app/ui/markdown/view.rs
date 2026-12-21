use super::*;
use gpui_component::{
    scroll::ScrollableElement,
    text::{TextView, TextViewStyle},
};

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

impl Render for Markdown {
    fn render(&mut self, _: &mut Window, cx: &mut ContextMd) -> impl IntoElement {
        let render = cx.processor(|v, i, w, cx| v.block(i, w, cx).into_any_element());
        div()
            .size_full()
            .relative()
            .child(list(self.list.clone(), render).size_full().pb(px(120.)))
            .vertical_scrollbar(&self.list)
    }
}

impl Markdown {
    fn block(&self, i: usize, w: &mut Window, cx: &mut ContextMd) -> Div {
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
            .max_w(px(830.))
            .pr(px(if self.compact.get() { 12. } else { 42. }))
            .pl(px(4.))
            .items_start();
        let Some(block) = self.doc.blocks.get(i) else {
            return shell.child(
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
        let (font, height, margin) = match block.kind {
            Kind::Heading(1) if i == 0 && self.compact.get() => (28., 36., 0.),
            Kind::Heading(1) if i == 0 => (38., 48., 0.),
            Kind::Heading(1) => (29., 38., 20.),
            Kind::Heading(2) => (24., 33., 16.),
            Kind::Heading(_) => (20., 29., 12.),
            Kind::Code => (14., 22., 0.),
            _ => (16., 25., 0.),
        };
        // Borders and backgrounds reach the line edges, unlike paragraph text.
        let padding_y = match block.kind {
            Kind::Code | Kind::Quote | Kind::Other => 9.,
            _ => 3.,
        };
        let heading = matches!(block.kind, Kind::Heading(_));
        let mut content = row()
            .items_start()
            .flex_1()
            .text_size(px(font))
            .line_height(px(height))
            .when(heading, |s| s.font_weight(FontWeight::BOLD))
            .when(block.kind == Kind::Quote, |s| {
                s.border_l_2().border_color(tone(INK)).pl(px(14.))
            });
        match block.kind {
            Kind::Bullet => content = content.child(div().w(px(23.)).pl(px(4.)).child("•")),
            Kind::Number => {
                content = content.child(div().pr(px(8.)).child(block.prefix.trim().to_owned()))
            }
            Kind::Task(done) => {
                content = content
                    .child(
                        row().h(px(height)).pr(px(9.)).child(
                            row()
                                .id(("task", i))
                                .debug_selector(|| format!("task-{i}"))
                                .size(px(16.))
                                .rounded(px(3.))
                                .border_1()
                                .border_color(tone(if done { ACCENT } else { MUTED }))
                                .justify_center()
                                .cursor_pointer()
                                .when(done, |s| {
                                    s.bg(tone(ACCENT)).child(
                                        icon("check").size(px(13.)).text_color(tone(ON_ACCENT)),
                                    )
                                })
                                .on_click(cx.listener(move |v, _, w, cx| v.check(i, w, cx))),
                        ),
                    )
                    .when(done, |s| s.text_color(tone(MUTED)));
            }
            _ => {}
        }
        let body = div().min_w_0().flex_1().min_h(px(height));
        content = if let Some(e) = edit {
            content.child(
                body.when(block.kind == Kind::Code, |d| {
                    d.bg(tone(RAISED))
                        .p(px(14.))
                        .rounded(px(7.))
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
                .on_click(cx.listener(move |v, _, w, cx| {
                    if block_is_divider {
                        v.insert(i, w, cx);
                    } else {
                        v.edit(i, usize::MAX, w, cx);
                    }
                }));
            content.child(if block.kind == Kind::Divider {
                item.pt(px(12.)).child(div().h(px(1.)).bg(tone(EDGE)))
            } else if block.body.is_empty() && block.kind != Kind::Code {
                item.text_color(tone(MUTED)).child(if i == 0 {
                    "Click to write, or type '/' for commands"
                } else {
                    ""
                })
            } else {
                let text = if block.kind == Kind::Code {
                    block.source()
                } else {
                    block.body.clone()
                };
                let style = TextViewStyle::default().paragraph_gap(rems(0.)).code_block(
                    StyleRefinement::default()
                        .rounded(px(7.))
                        .bg(tone(RAISED))
                        .p(px(14.))
                        .font_family(Theme::global(cx).mono_font_family.clone())
                        .text_size(px(14.))
                        .line_height(px(22.)),
                );
                item.child(TextView::markdown(("block-text", i), text, w, cx).style(style))
            })
        };
        let group = format!("md-{i}");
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
                        .cursor(CursorStyle::OpenHand)
                        .child(icon("grip"))
                        .on_drag(drag, |drag, _, _, cx| cx.new(|_| drag.clone()))
                        .on_click(cx.listener(move |v, _, w, cx| {
                            v.edit(i, usize::MAX, w, cx);
                            v.menu = Some(0);
                        })),
                );
        let row = base
            .id(("block", i))
            .debug_selector(|| format!("block-{i}"))
            .group(group)
            .py(px(padding_y))
            .mt(px(margin))
            .drag_over::<DragBlock>(|s, _, _, _| s.bg(tone(SELECTION)))
            .on_drop(cx.listener(move |v, drag: &DragBlock, w, cx| {
                if drag.0 == cx.entity_id() {
                    v.reorder(drag.1, i, w, cx);
                }
            }))
            .child(controls)
            .child(content)
            .when(edit.is_some() && self.menu.is_some(), |s| {
                s.child(
                    div()
                        .absolute()
                        .left(px(52.))
                        .top_full()
                        .child(self.popup(cx)),
                )
            });
        shell.child(row.when(
            edit.is_some_and(|e| e.selected) && self.menu.is_none() && block.kind != Kind::Code,
            |s| {
                s.child(
                    div()
                        .absolute()
                        .left(px(52.))
                        .top(px(-3.))
                        .child(self.format_bar(cx)),
                )
            },
        ))
    }
}
