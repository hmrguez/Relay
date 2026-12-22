use markdown::{ParseOptions, mdast::Node, to_mdast};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Text,
    Heading(u8),
    Bullet,
    Number,
    Task(bool),
    Quote,
    Code,
    Divider,
    Other,
}

impl Kind {
    pub fn list(self) -> bool {
        matches!(self, Self::Bullet | Self::Number | Self::Task(_))
    }

    pub fn prefix(self) -> &'static str {
        match self {
            Self::Heading(1) => "# ",
            Self::Heading(2) => "## ",
            Self::Heading(_) => "### ",
            Self::Bullet => "- ",
            Self::Number => "1. ",
            Self::Task(false) => "- [ ] ",
            Self::Task(true) => "- [x] ",
            Self::Quote => "> ",
            Self::Divider => "---",
            _ => "",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Block {
    pub kind: Kind,
    pub before: String,
    pub prefix: String,
    pub body: String,
    pub suffix: String,
}

impl Block {
    pub fn text(body: &str) -> Self {
        Self {
            kind: Kind::Text,
            body: body.into(),
            before: String::new(),
            prefix: String::new(),
            suffix: String::new(),
        }
    }

    // Keep source spelling and whitespace, including fences and nonstandard list markers.
    fn parse(node: &Node, source: &str) -> Self {
        let mut block = Self::text(source);
        let mut end = source.len();
        let mut start = 0;
        block.kind = match node {
            Node::Heading(h) => {
                // Keep closing hashes and Setext underlines out of the editable text.
                if let (Some(first), Some(last)) = (h.children.first(), h.children.last()) {
                    let offset = node.position().unwrap().start.offset;
                    start = first.position().unwrap().start.offset - offset;
                    end = last.position().unwrap().end.offset - offset;
                } else {
                    start = end;
                }
                Kind::Heading(h.depth)
            }
            Node::Blockquote(_) if source.starts_with("> ") && !source.contains('\n') => {
                start = 2;
                Kind::Quote
            }
            Node::Code(_) if source.starts_with("```") || source.starts_with("~~~") => {
                let Some((head, rest)) = source.split_once('\n') else {
                    return block;
                };
                let last = rest.rsplit('\n').next().unwrap();
                if !last.trim().starts_with(&head[..3]) {
                    return block;
                }
                start = head.len() + 1;
                end = source.len() - last.len();
                if end == start {
                    return block;
                }
                if end > start {
                    end -= 1;
                    if source[..end].ends_with('\r') {
                        end -= 1;
                    }
                }
                Kind::Code
            }
            Node::ListItem(_) if !source.contains('\n') => {
                let Some((marker, rest)) = source.split_once(' ') else {
                    return block;
                };
                start = marker.len() + 1;
                if rest.starts_with("[ ] ") || rest.starts_with("[x] ") || rest.starts_with("[X] ")
                {
                    start += 4;
                    Kind::Task(!rest.starts_with("[ ] "))
                } else if marker.starts_with(|c: char| c.is_ascii_digit()) {
                    Kind::Number
                } else {
                    Kind::Bullet
                }
            }
            Node::ThematicBreak(_) => {
                start = end;
                Kind::Divider
            }
            Node::Paragraph(_) => Kind::Text,
            _ => Kind::Other,
        };
        block.prefix = source[..start].into();
        block.body = source[start..end].into();
        block.suffix = source[end..].into();
        block
    }

    pub fn convert(&mut self, kind: Kind, nl: &str) {
        self.kind = kind;
        self.prefix = kind.prefix().into();
        self.suffix.clear();
        if kind == Kind::Code {
            self.prefix = format!("```{nl}");
            self.suffix = format!("{nl}```");
        }
    }

    pub fn source(&self) -> String {
        format!("{}{}{}", self.prefix, self.body, self.suffix)
    }
}

pub struct Document {
    pub blocks: Vec<Block>,
    pub nl: &'static str,
    trailing: String,
}

impl Document {
    pub fn parse(text: &str) -> Self {
        let mut blocks = vec![];
        let mut cursor = 0;
        let mut push = |node: &Node| {
            let Some(pos) = node.position() else { return };
            let a = pos.start.offset;
            let b = a + text[a..pos.end.offset].trim_end_matches(['\r', '\n']).len();
            let mut block = Block::parse(node, &text[a..b]);
            block.before = text[cursor..a].to_owned();
            blocks.push(block);
            cursor = b;
        };
        if let Ok(Node::Root(root)) = to_mdast(text, &ParseOptions::gfm()) {
            for node in &root.children {
                if let Node::List(list) = node {
                    for item in &list.children {
                        push(item);
                    }
                } else {
                    push(node);
                }
            }
        }
        if blocks.is_empty() {
            blocks.push(Block::text(text));
            cursor = text.len();
        }
        Self {
            blocks,
            nl: if text.contains("\r\n") { "\r\n" } else { "\n" },
            trailing: text[cursor..].into(),
        }
    }

    pub fn source(&self) -> String {
        let mut result = String::new();
        for b in &self.blocks {
            for s in [&b.before, &b.prefix, &b.body, &b.suffix] {
                result.push_str(s);
            }
        }
        result.push_str(&self.trailing);
        result
    }

    pub fn insert(&mut self, at: usize, mut block: Block) {
        block.before = if block.kind.list() && self.blocks[at - 1].kind.list() {
            self.nl.into()
        } else {
            self.nl.repeat(2)
        };
        self.blocks.insert(at, block);
    }

    pub fn remove(&mut self, i: usize) {
        let old = self.blocks.remove(i);
        if self.blocks.is_empty() {
            self.blocks.push(Block::text(""));
        }
        if i == 0 {
            self.blocks[0].before = old.before;
        }
    }

    pub fn move_to(&mut self, from: usize, to: usize) {
        let block = self.blocks.remove(from);
        self.blocks.insert(to, block);
        let leading = if from == 0 {
            to
        } else if to == 0 {
            1
        } else {
            0
        };
        let prefix = std::mem::take(&mut self.blocks[leading].before);
        self.blocks[0].before = prefix;
        for i in [from, from + 1, to, to + 1] {
            if i > 0 && i < self.blocks.len() {
                let tight = self.blocks[i - 1].kind.list() && self.blocks[i].kind.list();
                self.blocks[i].before = self.nl.repeat(if tight { 1 } else { 2 });
            }
        }
    }
}

#[cfg(test)]
mod tests;
