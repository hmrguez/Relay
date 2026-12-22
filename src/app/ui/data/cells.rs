use super::*;

mod header;
pub(super) use header::Header;

#[derive(Clone, Copy, PartialEq)]
enum Target {
    Header(usize),
    Cell(usize, usize),
}
const PADDING: f32 = 12.;
const FONT_SIZE: f32 = 12.;

#[derive(Default)]
pub(super) struct Hover {
    cell: Option<Target>,
    origin: Point<Pixels>,
    pending: Option<Task<()>>,
    copied: bool,
}

impl Hover {
    fn clear(&mut self, cx: &mut Context<Self>) {
        if self.cell.is_some() && self.pending.is_none() {
            cx.notify();
        }
        *self = Self::default();
    }

    fn moved(&mut self, cell: Target, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        if event.dragging() {
            return self.clear(cx);
        }
        // Ignore small movements while waiting, then let the pointer reach the button.
        if self.cell == Some(cell)
            && (self.pending.is_none() || (event.position - self.origin).magnitude() < 4.)
        {
            return;
        }
        self.clear(cx);
        self.cell = Some(cell);
        self.origin = event.position;
        let delay = cx.background_executor().timer(Duration::from_millis(300));
        self.pending = Some(cx.spawn(async move |weak, cx| {
            delay.await;
            let _ = weak.update(cx, |hover, cx| {
                hover.pending = None;
                cx.notify();
            });
        }));
    }
}

fn track(view: Stateful<Div>, target: Target, hover: &Entity<Hover>) -> Stateful<Div> {
    let movement = hover.clone();
    let leave = hover.clone();
    view.on_mouse_move(move |event, _, cx| {
        movement.update(cx, |h, cx| h.moved(target, event, cx));
    })
    .on_hover(move |inside, _, cx| {
        if !inside && leave.read(cx).cell == Some(target) {
            leave.update(cx, Hover::clear);
        }
    })
}

fn column(width: f32) -> Div {
    div()
        .w(px(width))
        .flex_none()
        .px(px(PADDING))
        .border_r_1()
        .border_color(tone(LINE))
}

pub(super) fn result_row(i: usize, hover: Entity<Hover>, cx: &Cx) -> Stateful<Div> {
    row()
        .id(("result", i))
        .debug_selector(|| format!("result-{i}"))
        .font_family(Theme::global(cx).mono_font_family.clone())
        .text_size(px(FONT_SIZE))
        .on_scroll_wheel(move |_, _, cx| hover.update(cx, Hover::clear))
        .on_click(cx.listener(move |v, _, _, cx| {
            if let Some(row) = v.console.grid().rows.get(i) {
                cx.write_to_clipboard(ClipboardItem::new_string(row.join("\t")));
            }
        }))
}

pub(super) fn result_cell(
    width: f32,
    at: (usize, usize),
    value: String,
    hover: &Entity<Hover>,
    w: &Window,
    cx: &App,
) -> Stateful<Div> {
    let target = Target::Cell(at.0, at.1);
    let state = hover.read(cx);
    let value = SharedString::from(value);
    column(width)
        .id(("cell", at.1))
        .relative()
        .h_full()
        .flex()
        .items_center()
        .child(div().truncate().child(if value.contains(['\n', '\r']) {
            value.replace(['\n', '\r'], " ").into()
        } else {
            value.clone()
        }))
        .map(|d| track(d, target, hover))
        .when(state.cell == Some(target) && state.pending.is_none(), |d| {
            let hover = hover.clone();
            d.children(preview(&value, width, state.origin, w, cx))
                .child(
                    row()
                        .id("copy-cell")
                        .debug_selector(|| "copy-cell".into())
                        .absolute()
                        .right(px(3.))
                        .size(px(20.))
                        .justify_center()
                        .rounded(px(5.))
                        .border_1()
                        .border_color(tone(EDGE))
                        .bg(tone(MENU))
                        .hover(|d| d.bg(tone(SELECTED)))
                        .cursor_pointer()
                        .child(if state.copied {
                            icon("check").size(px(13.)).text_color(tone(SUCCESS))
                        } else {
                            icon("copy").size(px(13.)).text_color(tone(INK))
                        })
                        .tooltip(|w, cx| Tooltip::new("Copy cell").build(w, cx))
                        .on_click(move |_, _, cx| {
                            cx.stop_propagation();
                            cx.write_to_clipboard(ClipboardItem::new_string(value.to_string()));
                            hover.update(cx, |h, cx| {
                                h.copied = true;
                                cx.notify();
                            });
                        }),
                )
        })
}

fn preview(
    value: &SharedString,
    width: f32,
    origin: Point<Pixels>,
    w: &Window,
    cx: &App,
) -> Option<Div> {
    // Measure only the paused cell, using the same font and insets as the grid.
    let mut style = w.text_style();
    style.font_family = Theme::global(cx).mono_font_family.clone();
    if !value.contains(['\n', '\r']) {
        let line =
            w.text_system()
                .layout_line(value, px(FONT_SIZE), &[style.to_run(value.len())], None);
        if line.width <= px(width - 2. * PADDING - 1.) {
            return None;
        }
    }

    let viewport = w.viewport_size();
    let popup = div()
        .id("cell-preview")
        .debug_selector(|| "cell-preview".into())
        .flex_none()
        .max_w(px(520.).min(viewport.width - px(16.)))
        .max_h(px(320.).min(viewport.height * 0.4))
        .overflow_y_scroll()
        .occlude()
        .rounded(px(6.))
        .border_1()
        .border_color(tone(EDGE))
        .shadow_md()
        .bg(tone(MENU))
        .text_color(tone(INK))
        .whitespace_normal()
        .px(px(10.))
        .py(px(6.))
        .child(
            div()
                .debug_selector(|| "preview-text".into())
                .child(value.clone()),
        )
        // Keep the cell hovered while the pointer scrolls the preview.
        .on_mouse_move(|_, _, cx| cx.stop_propagation());
    Some(popover(popup, origin, w))
}

fn popover(popup: impl IntoElement, origin: Point<Pixels>, w: &Window) -> Div {
    let above = origin.y > w.viewport_size().height / 2.;
    let anchor = anchored()
        .anchor(if above {
            Corner::BottomLeft
        } else {
            Corner::TopLeft
        })
        .snap_to_window_with_margin(px(8.))
        .child(popup);
    div()
        .absolute()
        .left_0()
        .top(if above { relative(0.) } else { relative(1.) })
        .child(deferred(anchor))
}

#[cfg(test)]
mod tests;
