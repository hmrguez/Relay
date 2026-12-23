//! Source coordinates are independent of syntax highlighting and diff layout.
use anyhow::{Result, ensure};
use similar::{DiffOp, DiffTag, TextDiff};
use std::{ops::Range, sync::Arc, time::Duration};

pub struct Comparison {
    pub text: [Arc<str>; 2],
    pub ops: Vec<DiffOp>,
}

impl Comparison {
    pub fn new(old: Arc<str>, new: Arc<str>) -> Result<Self> {
        let ops = line_ops(&old, &new)?;
        Ok(Self {
            text: [old, new],
            ops,
        })
    }

    // Only subdivide a one-sided change. Never guess alignment inside a replacement.
    pub fn spans(&self, cuts: [&[usize]; 2]) -> Vec<[Span; 2]> {
        let offsets = self.text.each_ref().map(|text| {
            let mut offsets = vec![0];
            for line in text.split_inclusive('\n') {
                offsets.push(offsets.last().unwrap() + line.len());
            }
            offsets
        });
        let mut edits = Vec::new();
        for (op, delta) in self.ops.iter().enumerate() {
            if delta.tag() == DiffTag::Equal {
                continue;
            }
            let mut ranges = [delta.old_range(), delta.new_range()];
            let mut push = |ranges: &[Range<usize>; 2]| {
                edits.push(std::array::from_fn(|i| {
                    let r = &ranges[i];
                    Span {
                        op,
                        lines: r.start + 1..r.end + 1,
                        bytes: offsets[i][r.start]..offsets[i][r.end],
                    }
                }));
            };
            for i in 0..2 {
                if !ranges[1 - i].is_empty() {
                    continue;
                }
                let boundaries = cuts[i];
                let start = boundaries.partition_point(|&n| n <= ranges[i].start);
                for &cut in &boundaries[start..] {
                    if cut >= ranges[i].end {
                        break;
                    }
                    let mut part = ranges.clone();
                    part[i].end = cut;
                    push(&part);
                    ranges[i].start = cut;
                }
            }
            push(&ranges);
        }
        if !self.covered(&edits) {
            // Fall back to the original operations for any invalid partition.
            if cuts.iter().any(|c| !c.is_empty()) {
                return self.spans([&[], &[]]);
            }
            unreachable!("line operations must partition their own ranges");
        }
        edits
    }

    fn covered(&self, edits: &[[Span; 2]]) -> bool {
        let mut next = edits.iter().peekable();
        for (op, delta) in self.ops.iter().enumerate() {
            if delta.tag() == DiffTag::Equal {
                continue;
            }
            let ranges = [delta.old_range(), delta.new_range()];
            let mut cursor = ranges.each_ref().map(|r| r.start + 1);
            while let Some(pair) = next.next_if(|p| p[0].op == op) {
                for i in 0..2 {
                    if pair[i].lines.start != cursor[i] || pair[i].lines.end < cursor[i] {
                        return false;
                    }
                    cursor[i] = pair[i].lines.end;
                }
            }
            if cursor != ranges.map(|r| r.end + 1) {
                return false;
            }
        }
        next.next().is_none()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Span {
    pub op: usize,
    /// Half-open, one-based line numbers. An empty side has no jump target.
    pub lines: Range<usize>,
    pub bytes: Range<usize>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_bytes_survive_splits_tabs_crlf_and_missing_final_newlines() {
        let c = Comparison::new("x\r\n".into(), "x\r\n\t🦀\n\ra\nlast".into()).unwrap();
        let edits = c.spans([&[], &[0, 2, 3, 7]]);
        assert_eq!(edits.len(), 3);
        assert!(edits.iter().all(|e| e[0].lines.is_empty()));
        assert_eq!(edits[0][1].lines, 2..3);
        assert_eq!(&c.text[1][edits[0][1].bytes.clone()], "\t🦀\n");
        assert_eq!(&c.text[1][edits[2][1].bytes.clone()], "last");
        assert!(!c.covered(&edits[1..]));
        let c = Comparison::new("a\nb\nc\n".into(), "d\ne".into()).unwrap();
        assert_eq!(c.spans([&[1], &[1]]).len(), 1);
        assert!(Comparison::new("".into(), "\0".into()).is_err());
    }
}
mod next;
mod order;
mod origin;
mod patterns;
pub use patterns::Pattern;
mod outline;
mod rules;
mod syntax;
mod trace;
pub use outline::{Configs, File, Outline};
mod bindings;
#[cfg(test)]
mod cases;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Rules {
    pub origins: bool,
    pub fragments: bool,
    pub similar: bool,
    pub copies: bool,
    pub minimum: usize,
    pub spacing: bool,
    pub receivers: bool,
    pub props: bool,
    pub order: bool,
    pub syntax: bool,
    pub next: bool,
    pub react: bool,
    pub links: bool,
    pub prioritize: bool,
}
impl Default for Rules {
    fn default() -> Self {
        Self {
            origins: true,
            fragments: true,
            similar: true,
            copies: true,
            minimum: 3,
            spacing: true,
            receivers: true,
            props: true,
            order: true,
            syntax: true,
            next: true,
            react: true,
            links: true,
            prioritize: true,
        }
    }
}

pub fn line_ops(old: &str, new: &str) -> Result<Vec<DiffOp>> {
    ensure!(
        !old.contains('\0') && !new.contains('\0'),
        "Binary files differ"
    );
    // Use the renderer's LF boundaries even for a literal CR in a line.
    let a = old.split_inclusive('\n').collect::<Vec<_>>();
    let b = new.split_inclusive('\n').collect::<Vec<_>>();
    let ops = TextDiff::configure()
        .timeout(Duration::from_millis(300))
        .diff_slices(&a, &b)
        .ops()
        .to_vec();
    Ok(ops)
}
