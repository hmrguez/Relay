use super::*;
mod forms;
mod labels;
pub(super) use forms::*;
pub(super) use labels::*;
pub(super) fn row() -> Div {
    div().flex().flex_row().items_center().min_w_0()
}
pub(super) fn col() -> Div {
    div().flex().flex_col().min_h_0().min_w_0()
}
pub(super) fn panel() -> Div {
    col()
        .bg(tone(BG))
        .border_1()
        .border_color(tone(LINE))
        .rounded(px(12.))
        .overflow_hidden()
}
pub(super) fn strip() -> Div {
    row()
        .h(px(42.))
        .px(px(12.))
        .gap(px(5.))
        .flex_none()
        .border_b_1()
        .border_color(tone(LINE))
}
pub(super) fn keycap(text: impl Into<SharedString>) -> Div {
    dim(text)
        .text_size(px(12.))
        .px(px(5.))
        .rounded(px(5.))
        .border_1()
        .border_color(tone(EDGE))
}
pub(super) fn motion(cx: &App, ms: u64) -> Duration {
    if cx.global::<Preferences>().reduce_motion {
        Duration::from_nanos(1)
    } else {
        Duration::from_millis(ms)
    }
}
pub(super) fn appear(cx: &App, id: &'static str, view: Div) -> impl IntoElement {
    view.relative().with_animation(
        id,
        Animation::new(motion(cx, 155)).with_easing(ease_out_quint()),
        |d, t| d.opacity(0.35 + 0.65 * t).top(px((1. - t) * 6.)),
    )
}
pub(super) fn backdrop() -> Div {
    div()
        .absolute()
        .inset_0()
        .flex()
        .justify_center()
        .items_center()
        .occlude()
        .bg(Hsla::from(tone(SCRIM)).opacity(0.54))
}
pub(super) fn spacer() -> Div {
    div().flex_1()
}
pub(super) fn dim(s: impl Into<SharedString>) -> Div {
    div().text_color(tone(MUTED)).truncate().child(s.into())
}
pub(super) fn heading(s: &'static str) -> Div {
    div()
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(s)
}
pub(super) fn icon(n: &str) -> Svg {
    svg()
        .path(format!("icons/{n}.svg"))
        .size(px(15.))
        .flex_none()
        .text_color(tone(ICON))
}
pub(super) fn down() -> Svg {
    icon("chevron-down").size(px(13.))
}
pub(super) fn agent(a: Agent) -> Svg {
    icon(if a == Agent::Claude {
        "claude"
    } else {
        "codex"
    })
}
pub(super) fn badge(s: String, c: Token, sz: f32) -> Div {
    row()
        .justify_center()
        .flex_none()
        .rounded(px(2.))
        .bg(tone(c))
        .size(px(sz))
        .text_color(tone(ON_ACCENT))
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(sz * 0.62))
        .child(s)
}
pub(super) fn keyboard_control(d: Stateful<Div>) -> Stateful<Div> {
    d.tab_index(0)
        .focus(|d| d.visible().border_1().border_color(tone(LINK)))
}
pub(super) fn click(id: impl Into<ElementId>, action: A, cx: &Cx) -> Stateful<Div> {
    keyboard_control(list_item(id, action, cx))
}
// Arrow-key lists have a single focus stop, independent of their length.
pub(super) fn list_item(id: impl Into<ElementId>, action: A, cx: &Cx) -> Stateful<Div> {
    action_item(id, action, cx)
        .active(|d| d.bg(tone(SELECTED)).opacity(0.82))
        .hover(|d| d.bg(tone(HOVER)))
}

pub(super) fn primary(d: Stateful<Div>) -> Stateful<Div> {
    d.h(px(30.))
        .px(px(14.))
        .gap(px(5.))
        .rounded(px(7.))
        .border_1()
        .border_color(tone(ACCENT))
        .bg(tone(ACCENT))
        .text_color(tone(ON_ACCENT))
        .hover(|d| d.border_color(Hsla::from(tone(ON_ACCENT)).opacity(0.45)))
        .active(|d| d.border_color(tone(ON_ACCENT)))
}

pub(super) fn primary_button(
    id: &'static str,
    label: &'static str,
    action: A,
    cx: &Cx,
) -> Stateful<Div> {
    primary(keyboard_control(action_item(id, action, cx))).child(label)
}
fn action_item(id: impl Into<ElementId>, action: A, cx: &Cx) -> Stateful<Div> {
    row()
        .id(id)
        .rounded(px(7.))
        .cursor_pointer()
        .on_click(cx.listener(move |v, e: &ClickEvent, w, cx| {
            cx.stop_propagation();
            if matches!(e, ClickEvent::Keyboard(_)) {
                v.act(action.clone(), w, cx)
            } else {
                v.pointer_action(action.clone(), w, cx)
            }
        }))
}
pub(super) fn tool(n: &'static str, tip: &'static str, a: A, cx: &Cx) -> Stateful<Div> {
    let key = hint(&a, cx);
    tool_with_hint(n, tip, a, key, cx)
}
pub(super) fn tool_with_hint(
    n: &'static str,
    tip: &'static str,
    a: A,
    key: String,
    cx: &Cx,
) -> Stateful<Div> {
    let title = if key.is_empty() {
        tip.to_owned()
    } else {
        format!("{tip}   {key}")
    };
    click(tip, a, cx)
        .justify_center()
        .size(px(28.))
        .rounded_full()
        .flex_none()
        .child(icon(n))
        .tooltip(move |w, cx| Tooltip::new(title.clone()).build(w, cx))
}
pub(super) fn button(id: &'static str, label: &'static str, a: A, cx: &Cx) -> Stateful<Div> {
    click(id, a, cx)
        .h(px(29.))
        .bg(tone(RAISED))
        .px(px(10.))
        .gap(px(5.))
        .border_1()
        .border_color(tone(EDGE))
        .child(label)
}
pub(super) fn editor_inset(d: Div) -> Div {
    d.pt(px(8.)).pl(px(4.))
}
pub(super) fn code(field: &Field, cx: &App) -> Input {
    let prefs = &cx.global::<Preferences>().behavior;
    Input::new(field)
        .appearance(false)
        .bordered(false)
        .focus_bordered(false)
        .h_full()
        .p_0()
        .text_size(px(prefs.font_size.into()))
        .line_height(px((prefs.font_size + prefs.leading).into()))
        .font_family(Theme::global(cx).mono_font_family.clone())
}

pub(super) fn compact_tab(
    label: &'static str,
    selected: bool,
    action: A,
    cx: &Cx,
) -> Stateful<Div> {
    let d = if selected {
        row().id(label)
    } else {
        click(label, action, cx)
    };
    d.px(px(11.))
        .h(px(27.))
        .rounded_full()
        .flex_none()
        .bg(tone(if selected { SELECTED } else { RAISED }))
        .text_size(px(12.))
        .text_color(tone(if selected { INK } else { MUTED }))
        .border_1()
        .border_color(tone(LINE))
        .child(label)
}
impl Ide {
    // Removing the builder also clears GPUI's pending tooltip when a keyboard
    // shortcut opens a picker under a stationary pointer.
    pub(super) fn full_label(&self, d: Stateful<Div>, label: String) -> Stateful<Div> {
        d.when(!self.overlay_active(), |d| {
            d.tooltip(move |w, cx| Tooltip::new(label.clone()).build(w, cx))
        })
    }
}

/// Render only the viewport. All entries, including headers and footers, must
/// have the same height because GPUI measures a single representative row.
pub(super) fn virtual_rows<R: IntoElement>(
    id: impl Into<ElementId>,
    count: usize,
    cx: &Cx,
    render: impl Fn(&Ide, usize, &Cx) -> R + 'static,
) -> UniformList {
    uniform_list(
        id,
        count,
        cx.processor(move |v, range: std::ops::Range<usize>, _, cx| {
            range.map(|i| render(v, i, cx)).collect::<Vec<_>>()
        }),
    )
    .w_full()
    .flex_1()
}
