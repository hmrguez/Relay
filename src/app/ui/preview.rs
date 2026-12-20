use super::*;
use editor::{Picture, Preview};
use gpui_component::text::{TextView, TextViewStyle};

impl Ide {
    pub(super) fn preview_toggle(&self, cx: &Cx) -> Stateful<Div> {
        let action = A::Editor(EditorAction::TogglePreview);
        let (label, tip) = if self.editor.preview.is_some() {
            ("Raw", "Edit source")
        } else {
            ("Preview", "Show preview")
        };
        let key = hint(&action, cx);
        button(label, label, action, cx)
            .h(px(26.))
            .flex_none()
            .text_size(px(12.))
            .tooltip(move |w, cx| {
                Tooltip::new(format!("{tip}   {key}").trim().to_owned()).build(w, cx)
            })
    }

    pub(super) fn file_view(&self, path: &Path, cx: &Cx) -> Div {
        let body = col()
            .flex_1()
            .size_full()
            .overflow_hidden()
            .bg(tone(EDITOR));
        match &self.editor.preview {
            Some(Preview::Markdown(text)) => body.items_center().child(Markdown {
                id: self.editor.buffers[path].input.entity_id(),
                text: text.clone(),
            }),
            Some(Preview::Image(picture, _) | Preview::Svg(picture)) => body.child(picture.clone()),
            None => body
                .pt(px(8.))
                .pl(px(4.))
                .child(code(&self.editor.buffers[path].input, cx).text_color(tone(CODE)))
                .on_scroll_wheel(cx.listener(|v, _, _, cx| {
                    v.editor.docs.dismiss(cx);
                }))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(|v, e: &MouseDownEvent, w, cx| {
                        v.act(A::Git(GitAction::Menu(Some(e.position))), w, cx)
                    }),
                )
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|v, e: &MouseUpEvent, w, cx| {
                        if e.modifiers.platform {
                            v.definition(w, cx)
                        }
                    }),
                ),
        }
    }
}

#[derive(IntoElement)]
struct Markdown {
    id: EntityId,
    text: SharedString,
}

impl RenderOnce for Markdown {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let style = TextViewStyle::default()
            .paragraph_gap(rems(0.85))
            .heading_font_size(|level, _| {
                px(match level {
                    1 => 24.,
                    2 => 20.,
                    3 => 17.,
                    _ => 15.,
                })
            })
            .code_block(
                StyleRefinement::default()
                    .rounded(px(7.))
                    .bg(tone(RAISED))
                    .p(px(12.))
                    .font_family(Theme::global(cx).mono_font_family.clone())
                    .text_size(px(13.))
                    .line_height(px(22.)),
            );
        div()
            .size_full()
            .max_w(px(840.))
            .p(px(24.))
            .whitespace_normal()
            .text_size(px(14.))
            .line_height(px(22.))
            .when_else(
                self.text.is_empty(),
                |d| d.child(dim("Empty Markdown file")),
                |d| {
                    d.child(
                        TextView::markdown(("markdown", self.id), self.text, w, cx)
                            .style(style)
                            .selectable(true)
                            .scrollable(true),
                    )
                },
            )
    }
}

impl Render for Picture {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let view = col().size_full().items_center().justify_center().p(px(24.));
        match &self.result {
            None => view.child(div().text_color(tone(MUTED)).child("Loading preview…")),
            Some(Err(error)) => view
                .gap(px(6.))
                .child(heading("Couldn’t render preview"))
                .child(
                    div()
                        .max_w(px(420.))
                        .whitespace_normal()
                        .text_center()
                        .text_color(tone(MUTED))
                        .child(error.to_string()),
                ),
            Some(Ok(image)) => {
                let dimensions = image.size(0);
                view.child(
                    div()
                        .relative()
                        .size_full()
                        .child(
                            canvas(
                                |_, _, _| (),
                                move |bounds, _, w, _| {
                                    checkerboard(
                                        ObjectFit::Contain.get_bounds(bounds, dimensions),
                                        w,
                                    );
                                },
                            )
                            .absolute()
                            .inset_0(),
                        )
                        .child(
                            img(image.clone())
                                .size_full()
                                .object_fit(ObjectFit::Contain),
                        ),
                )
            }
        }
    }
}

fn checkerboard(area: Bounds<Pixels>, w: &mut Window) {
    w.paint_quad(fill(area, tone(RAISED)));
    let step = px(16.);
    let mut y = area.top();
    let mut odd = false;
    while y < area.bottom() {
        let mut x = area.left() + if odd { step } else { px(0.) };
        while x < area.right() {
            let size = size(step.min(area.right() - x), step.min(area.bottom() - y));
            w.paint_quad(fill(Bounds::new(point(x, y), size), tone(HOVER)));
            x += step * 2.;
        }
        y += step;
        odd = !odd;
    }
}
