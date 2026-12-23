use super::Terminal;
use crate::project::Agent;
use vt100::{Color, Screen};

impl Terminal {
    pub fn live_reply(&self, agent: Agent, previous: Option<&str>) -> Option<String> {
        let parser = self.process.parser.lock().unwrap();
        reply(parser.screen(), agent, previous)
    }
}

// Read the last painted frame, never raw PTY chunks. Both CLIs overwrite cells,
// move the cursor and redraw earlier lines while streaming a single response.
fn reply(screen: &Screen, agent: Agent, previous: Option<&str>) -> Option<String> {
    if screen.scrollback() != 0 {
        return None;
    }
    let (_, width) = screen.size();
    let rows: Vec<_> = screen.rows(0, width).collect();
    let (prompt, marks) = match agent {
        Agent::Claude => ('❯', &['⏺', '●'][..]),
        Agent::Codex => ('›', &['•'][..]),
    };
    let end = rows.iter().rposition(|r| r.starts_with(prompt))?;
    // Codex moves the interrupt hint below the input only while streaming
    // prose. During tool use it sits on the Working line above the input.
    if agent == Agent::Codex
        && !rows[end + 1..]
            .iter()
            .any(|r| r.contains("esc to interrupt"))
    {
        return None;
    }
    let rows = &rows[..end];
    let start = rows
        .iter()
        .rposition(|r| r.starts_with(marks) || r.starts_with(prompt));
    let mut lines = vec![];
    let first = if let Some(i) = start {
        let text = rows[i].strip_prefix(marks)?.trim();
        let marker = screen.cell(i as u16, 0)?;
        if text.is_empty() || text.contains("esc to interrupt") {
            return None;
        }
        match agent {
            Agent::Claude => {
                // Claude also uses a bullet for tools, with a colored status
                // and/or a call signature. Never import arguments or results.
                let neutral = match marker.fgcolor() {
                    Color::Default | Color::Idx(0 | 7 | 8 | 15) => true,
                    Color::Rgb(r, g, b) => r == g && g == b,
                    _ => false,
                };
                if !neutral
                    || tool(text)
                    || text.starts_with("Thinking")
                    || text.contains("ctrl+o to expand")
                {
                    return None;
                }
            }
            Agent::Codex if !marker.dim() => return None,
            _ => {}
        }
        lines.push(text);
        i + 1
    } else {
        // The small Codex dock can have just two lines above its input.
        // Only continue an already identified reply when the marker scrolls out.
        previous?;
        0
    };
    for row in &rows[first..] {
        let row = row.trim_end();
        if row.is_empty() {
            lines.push("");
        } else if let Some(line) = row.strip_prefix("  ") {
            if line.trim_start().starts_with('⎿') {
                return None;
            }
            if line.contains("/effort") || line.contains("esc to interrupt") {
                break;
            }
            lines.push(line);
        } else {
            break;
        }
    }
    let text = lines.join("\n");
    let text = text.trim_end();
    if text.is_empty() {
        return None;
    }
    if start.is_none() {
        return extend(previous?, text, agent);
    }
    // When Codex commits its streamed paragraph to terminal history it can
    // briefly paint both the committed and in-progress copies.
    if agent == Agent::Codex
        && let Some(previous) = previous
        && let Some(extra) = text.strip_prefix(previous)
        && extra.starts_with("\n\n")
        && previous.ends_with(extra.trim_start())
    {
        return None;
    }
    Some(text.to_owned())
}

fn tool(text: &str) -> bool {
    text.split_once('(').is_some_and(|(name, _)| {
        !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_alphanumeric() || "_-.".contains(c))
    })
}

// Join on whole rows so a repaint of the same viewport adds nothing. Claude
// scrolls a full page of overlapping lines. Codex can scroll one blank row
// between paragraphs, leaving no shared text.
fn extend(previous: &str, visible: &str, agent: Agent) -> Option<String> {
    // A redraw can also extend the last visible line in place.
    let mut tail = previous;
    for _ in 1..visible.lines().count() {
        let Some((head, _)) = tail.rsplit_once('\n') else {
            break;
        };
        tail = head;
    }
    let from = tail.rfind('\n').map_or(0, |i| i + 1);
    if visible.starts_with(&previous[from..]) {
        return Some(format!("{}{visible}", &previous[..from]));
    }
    let mut suffix = visible;
    loop {
        if let Some(prefix) = previous.strip_suffix(suffix)
            && (prefix.is_empty() || prefix.ends_with('\n'))
        {
            return Some(format!("{prefix}{visible}"));
        }
        suffix = suffix.rsplit_once('\n')?.0;
        if suffix.is_empty() {
            return (agent == Agent::Codex).then(|| format!("{previous}\n{visible}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Agent::*;

    fn frame(agent: Agent, text: &str, previous: Option<&str>) -> Option<String> {
        let mut p = vt100::Parser::new(24, 100, 10);
        let footer = match agent {
            Claude => {
                "\r\n       ◐ medium · /effort\r\n─────\r\n❯ \r\n─────\r\n  auto mode · esc to interrupt"
            }
            Codex => "\r\n\r\n› Ask Codex to do anything\r\n  ← for agents · esc to interrupt",
        };
        p.process(text.as_bytes());
        p.process(footer.as_bytes());
        reply(p.screen(), agent, previous)
    }

    #[test]
    fn claude_uses_the_last_reply_and_ignores_tools_and_the_input_area() {
        let text = "❯ hello\r\n⏺ Bash(secret)\r\n  ⎿  output\r\n\x1b[97m⏺\x1b[0m Hi\r\n\r\n  - item\r\n✻ Working…";
        assert_eq!(frame(Claude, text, None).unwrap(), "Hi\n\n- item");
        for text in [
            "⏺ prior reply\r\n❯ new prompt",
            "● Bash(secret)",
            "⏺ Read(file)",
            "⏺ tool\r\n  ⎿  result",
            "\x1b[32m⏺\x1b[0m Edit foo",
            "⏺ Thinking…",
            "  ⏺ indented output",
            "✻ Working…",
        ] {
            assert!(frame(Claude, text, None).is_none(), "{text}");
        }
    }

    #[test]
    fn codex_distinguishes_streaming_from_activity_and_scrollback() {
        let mut p = vt100::Parser::new(8, 100, 10);
        p.process("\r\n\r\n\r\n\x1b[2m• \x1b[22mHello\r\n• Working (2s • esc to interrupt)\r\n\r\n› \r\n  ? for shortcuts".as_bytes());
        assert!(reply(p.screen(), Codex, None).is_none());
        p.process("\r\x1b[K  esc to interrupt\x1b[5;1H\x1b[K  world".as_bytes());
        let text = reply(p.screen(), Codex, None).unwrap();
        assert_eq!(text, "Hello\nworld");
        p.process(b"\r\n\r\n\r\n\r\n");
        p.screen_mut().set_scrollback(1);
        assert!(reply(p.screen(), Codex, Some(&text)).is_none());
        assert!(frame(Codex, "• Ran command", None).is_none());
        assert!(frame(Codex, "\x1b[2m• Working (1s • esc to interrupt)", None).is_none());
        assert!(frame(Codex, "\x1b[2m• Hello\r\n\r\n  Hello", Some("Hello")).is_none());
    }

    #[test]
    fn scrolling_preserves_the_prefix_without_repeating_rows() {
        for agent in [Claude, Codex] {
            let text = frame(agent, "  two\r\n  three", Some("one\ntwo")).unwrap();
            assert_eq!(text, "one\ntwo\nthree");
            assert_eq!(
                frame(agent, "  two\r\n  three!", Some(&text)).unwrap(),
                "one\ntwo\nthree!"
            );
            assert!(frame(agent, "  orphan", None).is_none());
        }
        let text = frame(Codex, "\r\n  ## Next", Some("Start")).unwrap();
        assert_eq!(text, "Start\n\n## Next");
        assert_eq!(frame(Codex, "\r\n  ## Next", Some(&text)).unwrap(), text);
    }
}
