use super::*;
pub(in crate::app::ui) fn form_panel(width: f32, focus: &FocusHandle) -> Div {
    panel()
        .track_focus(focus)
        .tab_group()
        .w(px(width))
        .p(px(20.))
        .gap(px(14.))
        .bg(tone(RAISED))
        .border_color(tone(EDGE))
        .shadow_lg()
}
pub(in crate::app::ui) fn form_fields() -> Div {
    col()
        .rounded(px(11.))
        .bg(tone(MENU))
        .px(px(15.))
        .border_1()
        .border_color(tone(EDGE))
}
pub(in crate::app::ui) fn form_row(
    i: usize,
    label: &'static str,
    field: &Field,
    mono: bool,
    cx: &Cx,
) -> Div {
    row()
        .h(px(44.))
        .gap(px(12.))
        .when(i > 0, |d| d.border_t_1().border_color(tone(EDGE)))
        .child(div().w(px(120.)).child(label))
        .child(
            row()
                .flex_1()
                .h(px(30.))
                .bg(tone(RAISED))
                .border_1()
                .border_color(tone(EDGE))
                .in_focus(|s| s.border_color(tone(LINK)))
                .rounded(px(7.))
                .px(px(8.))
                .child(
                    Input::new(field)
                        .appearance(false)
                        .p_0()
                        .bordered(false)
                        .text_size(px(13.))
                        .when(mono, |s| {
                            s.font_family(Theme::global(cx).mono_font_family.clone())
                        }),
                ),
        )
}
pub(in crate::app::ui) fn cancel(d: Stateful<Div>) -> Stateful<Div> {
    d.h(px(30.)).px(px(12.)).child("Cancel")
}
