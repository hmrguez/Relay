use super::*;
use linkify::{LinkFinder, LinkKind};
use std::ops::RangeInclusive;

#[derive(PartialEq)]
pub(super) struct Link {
    pub(super) cells: RangeInclusive<Coord>,
    url: url::Url,
}

// Only inspect the logical line under the pointer. Byte offsets alone can't
// identify terminal columns when the line contains wide or combining characters.
fn link_at(screen: &vt100::Screen, (row, col): Coord) -> Option<Link> {
    let (rows, cols) = screen.size();
    let hit = screen.cell(row, col)?;
    if !hit.is_wide_continuation() && hit.contents().trim().is_empty() {
        return None;
    }
    let mut first = row;
    while first > 0 && screen.row_wrapped(first - 1) {
        first -= 1;
    }
    let width = usize::from(cols);
    let mut text = String::with_capacity(width);
    let mut offsets = Vec::with_capacity(width);
    for r in first..rows {
        for c in 0..cols {
            let cell = screen.cell(r, c)?;
            if cell.is_wide_continuation() {
                offsets.push(*offsets.last()?);
                continue;
            }
            offsets.push(text.len());
            if cell.has_contents() {
                text.push_str(cell.contents());
            } else {
                text.push(' ');
            }
        }
        if !screen.row_wrapped(r) {
            break;
        }
    }

    let at = offsets[usize::from(row - first) * width + usize::from(col)];
    let mut finder = LinkFinder::new();
    finder.kinds(&[LinkKind::Url]);
    let found = finder
        .links(&text)
        .find(|l| (l.start()..l.end()).contains(&at))?;
    // A soft wrap past the viewport could hide part of the destination.
    if found.end() == text.len() && screen.row_wrapped(rows - 1) {
        return None;
    }
    let url = url::Url::parse(found.as_str()).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    let coord = |i: usize| (first + (i / width) as u16, (i % width) as u16);
    let start = offsets.partition_point(|&b| b < found.start());
    let end = offsets.partition_point(|&b| b < found.end());
    Some(Link {
        cells: coord(start)..=coord(end - 1),
        url,
    })
}

impl Terminal {
    pub(super) fn pointer_link(
        &self,
        screen: &vt100::Screen,
        position: Point<Pixels>,
    ) -> Option<Link> {
        let (rows, cols) = screen.size();
        let p = position - self.origin;
        if p.x < px(0.)
            || p.y < px(0.)
            || p.x >= px(self.cell * f32::from(cols))
            || p.y >= px(self.line * f32::from(rows))
        {
            return None;
        }
        link_at(screen, self.screen_cell(position, screen))
    }

    pub(super) fn mouse_down(
        &mut self,
        e: &MouseDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        w.focus(&self.focus);
        let parser = self.process.parser.lock().unwrap();
        let screen = parser.screen();
        let p = self.screen_cell(e.position, screen);
        self.selection = Some((p, p));
        self.pressed_link = self.pointer_link(screen, e.position);
        cx.notify();
    }

    pub(super) fn mouse_move(
        &mut self,
        e: &MouseMoveEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let parser = self.process.parser.lock().unwrap();
        let screen = parser.screen();
        if e.dragging() {
            if let Some((a, b)) = self.selection {
                let end = self.screen_cell(e.position, screen);
                if end != b {
                    self.pressed_link = None;
                    self.hovered_link = None;
                    self.selection = Some((a, end));
                    cx.notify();
                }
            }
            return;
        }
        let link = self.pointer_link(screen, e.position);
        if self.hovered_link != link {
            self.hovered_link = link;
            cx.notify();
        }
    }

    pub(super) fn mouse_up(&mut self, e: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(link) = self.pressed_link.take() else {
            return;
        };
        // Output may have changed between pressing and releasing the button.
        let parser = self.process.parser.lock().unwrap();
        let screen = parser.screen();
        let p = self.screen_cell(e.position, screen);
        if self.selection == Some((p, p))
            && self.pointer_link(screen, e.position).as_ref() == Some(&link)
        {
            drop(parser);
            cx.open_url(link.url.as_str());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::link_at;

    #[test]
    fn wrapped_url_uses_terminal_columns_and_excludes_punctuation() {
        let mut parser = vt100::Parser::new(5, 14, 0);
        parser
            .process("界 e\u{301} (\x1b[34mhttp://localhost:5173/a(b)?x=1#ok\x1b[0m).".as_bytes());
        let screen = parser.screen();
        let link = link_at(screen, (1, 4)).unwrap();
        assert_eq!(link.url.as_str(), "http://localhost:5173/a(b)?x=1#ok");
        assert_eq!(link.cells.start(), &(0, 6));
        for row in 0..5 {
            for col in 0..14 {
                let i = row * 14 + col;
                let expected = (6..6 + link.url.as_str().len() as u16).contains(&i);
                assert_eq!(
                    link_at(screen, (row, col)).as_ref() == Some(&link),
                    expected,
                    "{row}, {col}"
                );
            }
        }
    }

    #[test]
    fn only_open_web_links_and_stop_at_hard_line_breaks() {
        let mut parser = vt100::Parser::new(4, 50, 0);
        parser.process(b"file:///tmp/x ftp://example.com https://a.test/p\r\nnext");
        let screen = parser.screen();
        assert!(link_at(screen, (0, 2)).is_none());
        assert!(link_at(screen, (0, 18)).is_none());
        assert!(link_at(screen, (1, 0)).is_none());
        assert_eq!(
            link_at(screen, (0, 36)).unwrap().url.as_str(),
            "https://a.test/p"
        );
    }
}
