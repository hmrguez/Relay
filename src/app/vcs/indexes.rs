use super::{App, Path, Vcs};
use std::cell::OnceCell;

pub(in crate::app) enum ChangeRow {
    Group(bool, usize, bool),
    File(usize),
}

type BranchRow = (&'static str, Option<usize>);

#[derive(Default)]
pub(super) struct Indexes {
    pub console: OnceCell<ConsoleLines>,
    pub changes: OnceCell<Vec<ChangeRow>>,
    pub branches: OnceCell<Vec<BranchRow>>,
    pub files: OnceCell<Vec<(usize, bool)>>,
}

impl Vcs {
    pub fn change_rows(&self) -> &[ChangeRow] {
        self.indexes.changes.get_or_init(|| {
            let mut rows = vec![];
            for new in [false, true] {
                let start = rows.len();
                let mut count = 0;
                let mut checked = true;
                for (i, c) in self
                    .repo
                    .changes
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| (r.code == "??") == new)
                {
                    count += 1;
                    checked &= self.checked.contains(&c.path);
                    if !self.folded[new as usize] {
                        rows.push(ChangeRow::File(i));
                    }
                }
                if !new || count > 0 {
                    rows.insert(start, ChangeRow::Group(new, count, checked));
                }
            }

            rows
        })
    }

    pub fn file_rows(&self) -> &[(usize, bool)] {
        self.indexes.files.get_or_init(|| {
            let mut rows = vec![];
            let mut folder = Path::new("");
            for (i, c) in self.files.iter().enumerate() {
                let dir = Path::new(&c.path).parent().unwrap_or(Path::new(""));
                if folder != dir {
                    folder = dir;
                    rows.push((i, true));
                }
                rows.push((i, false));
            }

            rows
        })
    }

    pub fn branch_rows(&self, cx: &App) -> &[BranchRow] {
        self.indexes.branches.get_or_init(|| {
            let q = self.branch_search.read(cx).value().to_lowercase();
            let mut rows = vec![];
            for (group, items) in [
                ("Local", &self.repo.locals),
                ("Remote", &self.repo.remotes),
                ("Tags", &self.repo.tags),
            ] {
                if items.is_empty() {
                    continue;
                }
                rows.push((group, None));
                let start = rows.len();
                for (i, b) in items.iter().enumerate() {
                    if q.is_empty() || b.to_lowercase().contains(&q) {
                        let entry = (group, Some(i));
                        if b == &self.repo.branch {
                            rows.insert(start, entry);
                        } else {
                            rows.push(entry);
                        }
                    }
                }
            }

            rows
        })
    }
}

pub(in crate::app) struct ConsoleLines {
    pub lines: Vec<std::ops::Range<usize>>,
    pub longest: Option<usize>,
}

impl Vcs {
    pub fn console_lines(&self) -> &ConsoleLines {
        self.indexes.console.get_or_init(|| {
            let mut start = 0;
            let lines: Vec<_> = self
                .output
                .split_inclusive('\n')
                .map(|s| {
                    let from = start;
                    start += s.len();
                    from..from + s.trim_end_matches(['\r', '\n']).len()
                })
                .collect();
            let longest = lines
                .iter()
                .enumerate()
                .max_by_key(|(_, range)| self.output[(*range).clone()].chars().count())
                .map(|(i, _)| i);
            ConsoleLines { lines, longest }
        })
    }
}
