use super::*;
use crate::palette::{self, Token};
use vt100::{Color, MouseProtocolEncoding, MouseProtocolMode};
fn color(c: Color, default: u32, base: &[u32; 16]) -> Hsla {
    rgb(match c {
        Color::Default => default,
        Color::Rgb(r, g, b) => u32::from_be_bytes([0, r, g, b]),
        Color::Idx(i) if i < 16 => base[i as usize],
        Color::Idx(i) if i >= 232 => u32::from(8 + (i - 232) * 10) * 0x10101,
        Color::Idx(i) => {
            let n = i - 16;
            let f = |v: u8| if v == 0 { 0 } else { 55 + 40 * v };
            u32::from_be_bytes([0, f(n / 36), f(n / 6 % 6), f(n % 6)])
        }
    })
    .into()
}
impl Render for Terminal {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let weak = cx.weak_entity();
        let base = palette::ANSI.map(palette::value);
        let fg_default = palette::value(Token::TERM_FG);
        let bg_default = palette::value(Token::TERM_BG);
        let family = gpui_component::Theme::global(cx).mono_font_family.clone();
        let TerminalStyle {
            font_size,
            line_height,
            inactive_cursor,
        } = cx
            .try_global::<TerminalStyle>()
            .copied()
            .unwrap_or(TerminalStyle {
                font_size: 13.,
                line_height: LINE,
                inactive_cursor: true,
            });
        self.line = line_height;
        let text = window.text_system();
        let id = text.resolve_font(&font(family.clone()));
        let cell = text
            .advance(id, px(font_size), '0')
            .map(|s| f32::from(s.width))
            .ok()
            .filter(|w| *w > 0.)
            .unwrap_or(DEFAULT_CELL * (font_size / 13.));
        self.cell = cell;
        let parser = self.process.parser.lock().unwrap();
        let s = parser.screen();
        if self.hovered_link.is_some() {
            self.hovered_link = self.pointer_link(s, window.mouse_position());
        }
        let mut view = div()
            .bg(rgb(bg_default))
            .id("pty")
            .size_full()
            .relative()
            .overflow_hidden()
            .when_else(
                self.hovered_link.is_some(),
                |d| d.cursor_pointer(),
                |d| d.cursor_text(),
            )
            .track_focus(&self.focus)
            .font_family(family)
            .text_size(px(font_size))
            .line_height(px(line_height))
            .whitespace_nowrap()
            .child(
                canvas(
                    move |b, _, cx| {
                        let _ = weak.update(cx, |v, _| {
                            v.origin = b.origin;
                            v.process.resize(
                                ((f32::from(b.size.height) / line_height) as u16).max(2),
                                ((f32::from(b.size.width) / cell) as u16).max(10),
                            );
                        });
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .on_key_down(cx.listener(Self::key))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::mouse_down))
            .on_mouse_move(cx.listener(Self::mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::mouse_up))
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|v, _, _, _| v.pressed_link = None),
            )
            .on_hover(cx.listener(|v, hovered: &bool, _, cx| {
                if !hovered && v.hovered_link.take().is_some() {
                    cx.notify();
                }
            }))
            .on_scroll_wheel(cx.listener(Self::scroll));
        let (rows, cols) = s.size();
        for row in 0..rows {
            let mut line = String::new();
            let mut spans: Vec<(std::ops::Range<usize>, HighlightStyle)> = vec![];
            for col in 0..cols {
                let Some(cell) = s.cell(row, col) else {
                    continue;
                };
                if cell.is_wide_continuation() {
                    continue;
                }
                let start = line.len();
                if cell.has_contents() {
                    line.push_str(cell.contents())
                } else {
                    line.push(' ')
                }
                let mut fg = color(cell.fgcolor(), fg_default, &base);
                let mut bg = color(cell.bgcolor(), bg_default, &base);
                if cell.inverse() {
                    std::mem::swap(&mut fg, &mut bg)
                }
                if self
                    .selection
                    .is_some_and(|(a, b)| a != b && (a.min(b)..=a.max(b)).contains(&(row, col)))
                {
                    bg = palette::tone(Token::SELECTION).into()
                }
                let style = HighlightStyle {
                    color: Some(fg),
                    background_color: Some(bg),
                    font_weight: cell.bold().then_some(FontWeight::BOLD),
                    font_style: cell.italic().then_some(FontStyle::Italic),
                    underline: self
                        .hovered_link
                        .as_ref()
                        .filter(|l| l.cells.contains(&(row, col)))
                        .map(|_| UnderlineStyle {
                            thickness: px(1.),
                            ..Default::default()
                        }),
                    fade_out: cell.dim().then_some(0.35),
                    ..Default::default()
                };
                if let Some((range, last)) = spans.last_mut()
                    && *last == style
                {
                    range.end = line.len()
                } else {
                    spans.push((start..line.len(), style))
                }
            }
            if !line.trim().is_empty() || spans.len() > 1 {
                view = view.child(
                    div()
                        .absolute()
                        .top(px(row as f32 * line_height))
                        .child(StyledText::new(line).with_highlights(spans)),
                );
            }
        }
        if (inactive_cursor || self.focus.is_focused(window))
            && !s.hide_cursor()
            && s.scrollback() == 0
            && !self.ended()
        {
            let (r, c) = s.cursor_position();
            view = view.child(
                div()
                    .absolute()
                    .left(px(c as f32 * cell))
                    .top(px(r as f32 * line_height))
                    .w(px(cell))
                    .h(px(line_height))
                    .border_1()
                    .border_color(palette::tone(Token::CARET))
                    .when(self.focus.is_focused(window), |d| {
                        d.bg(Hsla::from(palette::tone(Token::CARET)).opacity(0.27))
                    }),
            );
        }
        view
    }
}

impl Terminal {
    fn scroll(&mut self, e: &ScrollWheelEvent, _: &mut Window, cx: &mut Context<Self>) {
        let line_height = self.line;
        let dy = f32::from(e.delta.pixel_delta(px(line_height)).y);
        if matches!(e.touch_phase, TouchPhase::Started) || self.scroll_pixels * dy < 0. {
            self.scroll_pixels = 0.;
        }
        self.scroll_pixels += dy;
        let lines = (self.scroll_pixels / line_height) as isize;
        if lines == 0 {
            return;
        }
        self.scroll_pixels %= line_height;
        let mut parser = self.process.parser.lock().unwrap();
        let screen = parser.screen_mut();
        if screen.mouse_protocol_mode() != MouseProtocolMode::None
            && screen.mouse_protocol_encoding() == MouseProtocolEncoding::Sgr
        {
            // Full-screen apps like Claude use arrows for prompt history.
            // Report wheel presses at the pointer's one-based column and row.
            let (row, col) = self.screen_cell(e.position, screen);
            let button = if lines > 0 { 64 } else { 65 };
            let report = format!("\x1b[<{button};{};{}M", col + 1, row + 1);
            // Bound a single momentum event to one screen of wheel presses.
            let count = lines.unsigned_abs().min(usize::from(screen.size().0));
            let _ = self.process.input.send(report.repeat(count));
        } else if screen.alternate_screen() {
            let arrow = if lines > 0 { "\x1b[A" } else { "\x1b[B" };
            let _ = self.process.input.send(arrow.into());
        } else {
            screen.set_scrollback(screen.scrollback().saturating_add_signed(lines));
        }
        self.selection = None;
        cx.notify();
    }
}
