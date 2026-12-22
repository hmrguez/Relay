use super::*;

pub(in crate::app::ui) fn motion(cx: &App, ms: u64) -> Duration {
    if cx.global::<Preferences>().reduce_motion {
        Duration::from_nanos(1)
    } else {
        Duration::from_millis(ms)
    }
}
pub(in crate::app::ui) fn appear(cx: &App, id: &'static str, view: Div) -> impl IntoElement {
    view.relative().with_animation(
        id,
        Animation::new(motion(cx, 155)).with_easing(ease_out_quint()),
        |d, t| d.opacity(0.35 + 0.65 * t).top(px((1. - t) * 6.)),
    )
}

pub(in crate::app::ui) fn spinner(id: &'static str, cx: &App) -> AnyElement {
    let arc = icon("spinner").size(px(14.)).text_color(tone(LINK));
    if cx.global::<Preferences>().reduce_motion {
        return arc.into_any_element();
    }
    arc.with_animation(
        id,
        Animation::new(Duration::from_millis(900)).repeat(),
        |arc, t| {
            arc.with_transformation(Transformation::rotate(radians(std::f32::consts::TAU * t)))
        },
    )
    .into_any_element()
}
