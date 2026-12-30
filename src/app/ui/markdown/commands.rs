use super::*;
use Kind::*;

#[derive(Clone, Copy)]
pub(super) enum Command {
    Turn(Kind),
    Duplicate,
    Delete,
}

use Command::*;

impl Markdown {
    pub(super) fn commands(&self) -> Vec<(&'static str, &'static str, Command)> {
        let Some(edit) = &self.editing else {
            return vec![];
        };
        let block = &self.doc.blocks[edit.index];
        let delete = ("delete", "Delete", Delete);
        if block.kind == Metadata {
            return vec![delete];
        }
        let query = block
            .body
            .strip_prefix('/')
            .filter(|_| self.slash)
            .map(str::to_lowercase);
        // Keep slash aliases independent of the artwork.
        let mut choices: Vec<_> = [
            ("aa", "case-sensitive", "Text", Turn(Text)),
            ("h1", "heading-1", "Heading 1", Turn(Heading(1))),
            ("h2", "heading-2", "Heading 2", Turn(Heading(2))),
            ("h3", "heading-3", "Heading 3", Turn(Heading(3))),
            ("•", "bullets", "Bulleted list", Turn(Bullet)),
            ("1.", "numbered", "Numbered list", Turn(Number)),
            (
                "☑ todo task checkbox",
                "task",
                "To-do list",
                Turn(Task(false)),
            ),
            ("❝", "quote", "Quote", Turn(Quote)),
            ("<>", "code", "Code", Turn(Code)),
            ("—", "minus", "Divider", Turn(Divider)),
        ]
        .into_iter()
        .filter(|(alias, _, label, command)| {
            if let Some(q) = &query {
                format!("{alias} {label}").to_lowercase().contains(q)
            } else {
                !matches!(command, Turn(Divider)) || block.body.is_empty()
            }
        })
        .map(|(_, icon, label, command)| (icon, label, command))
        .collect();
        if query.is_none() {
            choices.push(("copy", "Duplicate", Duplicate));
            choices.push(delete);
        }
        choices
    }

    pub(super) fn choose(&mut self, command: Command, w: &mut Window, cx: &mut ContextMd) {
        let Some(e) = &self.editing else { return };
        let mut i = e.index;
        match command {
            Turn(kind) => {
                let b = &mut self.doc.blocks[i];
                if self.slash {
                    b.body.clear();
                }
                b.convert(kind, self.doc.nl);
                if i > 0 && !kind.list() && b.before == self.doc.nl {
                    b.before = self.doc.nl.repeat(2);
                }
                if kind == Divider {
                    self.doc.insert(i + 1, Block::text(""));
                    i += 1;
                }
            }
            Duplicate => {
                self.doc.insert(i + 1, self.doc.blocks[i].clone());
                i += 1;
            }
            Delete => {
                self.doc.remove(i);
                i = i.min(self.doc.blocks.len() - 1);
            }
        }
        self.sync(None, w, cx);
        self.edit(i, usize::MAX, w, cx);
    }

    pub(in crate::app) fn key(
        &mut self,
        key: &Keystroke,
        w: &mut Window,
        cx: &mut ContextMd,
    ) -> bool {
        let Some(e) = &self.editing else { return false };
        if !e.input.focus_handle(cx).is_focused(w) {
            return false;
        }
        let i = e.index;
        let kind = self.doc.blocks[i].kind;
        let multiline = kind.literal() || kind == Other;
        let input = e.input.clone();
        let k = key.key.as_str();
        let m = key.modifiers;
        if m.platform && !m.alt && !m.control {
            match k {
                "z" => self.restore(m.shift, w, cx),
                "b" if kind != Metadata => self.format_inline("**", w, cx),
                "i" if kind != Metadata => self.format_inline("*", w, cx),
                _ => return false,
            }
            return true;
        }
        if k == "enter" && m.shift && !m.control && !m.alt && !m.platform {
            let hard_break = if multiline { "" } else { "  " };
            let line = format!("{hard_break}{}", self.doc.nl);
            input.update(cx, |s, cx| s.replace_text_in_range(None, &line, w, cx));
            return true;
        }
        if m.shift || m.control || m.alt || m.platform {
            return false;
        }
        if let Some(selected) = self.menu {
            let choices = self.commands();
            let n = choices.len();
            match k {
                "escape" => {
                    self.menu = None;
                    self.slash = false;
                }
                "up" | "down" if n > 0 => {
                    self.menu = Some((selected + if k == "up" { n - 1 } else { 1 }) % n)
                }
                "enter" | "tab" if n > 0 => self.choose(choices[selected % n].2, w, cx),
                _ => return false,
            }
            cx.notify();
            return true;
        }
        let block = &self.doc.blocks[i];
        let cursor = input.read(cx).cursor();
        if cursor > block.body.len() || !block.body.is_char_boundary(cursor) {
            return false;
        }
        let len = block.body.len();
        if k == "backspace"
            && cursor == 0
            && input.update(cx, |s, cx| {
                !s.selected_text_range(false, w, cx)
                    .unwrap()
                    .range
                    .is_empty()
            })
        {
            return false;
        }
        match k {
            "escape" => {
                w.blur();
                self.finish(cx);
            }
            "up" if i > 0 && !block.body[..cursor].contains('\n') => {
                self.edit(i - 1, usize::MAX, w, cx)
            }
            "down" if i + 1 < self.doc.blocks.len() && !block.body[cursor..].contains('\n') => {
                self.edit(i + 1, 0, w, cx)
            }
            "enter" if !multiline => {
                if len == 0 && (kind.list() || kind == Quote) {
                    self.choose(Turn(Text), w, cx);
                } else {
                    let tail = self.doc.blocks[i].body.split_off(cursor);
                    let mut b = Block::text(&tail);
                    if kind.list() {
                        b.convert(
                            if matches!(kind, Task(_)) {
                                Task(false)
                            } else {
                                kind
                            },
                            self.doc.nl,
                        );
                        if kind == Number {
                            let number = self.doc.blocks[i]
                                .prefix
                                .trim()
                                .trim_end_matches(['.', ')'])
                                .parse::<u32>()
                                .unwrap_or(1);
                            b.prefix = format!("{}. ", number.saturating_add(1));
                        }
                    }
                    self.doc.insert(i + 1, b);
                    self.sync(None, w, cx);
                    self.edit(i + 1, 0, w, cx);
                }
            }
            "backspace" if cursor == 0 && !multiline => {
                if kind != Text {
                    self.choose(Turn(Text), w, cx);
                } else if i > 0 && self.doc.blocks[i - 1].kind != Metadata {
                    let offset = self.doc.blocks[i - 1].body.len();
                    let body = self.doc.blocks.remove(i).body;
                    self.doc.blocks[i - 1].body.push_str(&body);
                    self.sync(None, w, cx);
                    self.edit(i - 1, offset, w, cx);
                } else {
                    return false;
                }
            }
            _ => return false,
        }
        true
    }
}

pub(super) fn shortcut(text: &str) -> Option<Kind> {
    Some(match text {
        "# " => Heading(1),
        "## " => Heading(2),
        "### " => Heading(3),
        "- " | "* " => Bullet,
        "1. " => Number,
        "[] " | "[ ] " | "- [ ] " => Task(false),
        "> " => Quote,
        "``` " => Code,
        "--- " => Divider,
        _ => return None,
    })
}
