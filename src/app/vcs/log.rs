use super::{App, Commit, HashSet, OnceCell, Repo, Vcs};

#[derive(Clone, Copy)]
pub enum RefGroup {
    Local,
    Remote,
    Tags,
}

impl RefGroup {
    pub fn items(self, repo: &Repo) -> &[String] {
        match self {
            Self::Local => &repo.locals,
            Self::Remote => &repo.remotes,
            Self::Tags => &repo.tags,
        }
    }
}

#[derive(Clone, Copy)]
pub enum BranchRow {
    Head,
    Group(RefGroup),
    Ref(RefGroup, usize),
}

impl Vcs {
    pub fn branch_rows(&self, cx: &App) -> &[BranchRow] {
        self.branch_rows.get_or_init(|| {
            let query = self.branch_search.read(cx).value().to_lowercase();
            let mut rows = vec![BranchRow::Head];
            for group in [RefGroup::Local, RefGroup::Remote, RefGroup::Tags] {
                let items = group.items(&self.repo);
                if items.is_empty() {
                    continue;
                }
                rows.push(BranchRow::Group(group));
                let first = rows.len();
                for (i, name) in items.iter().enumerate() {
                    if query.is_empty() || name.to_lowercase().contains(&query) {
                        let entry = BranchRow::Ref(group, i);
                        if *name == self.repo.branch {
                            rows.insert(first, entry);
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

// Store only the changes to the lanes. Passing lines can be drawn from the
// counts, even when the previous commit is outside the visible range.
#[derive(Clone, Debug)]
pub struct GraphRow {
    pub lane: usize,
    pub incoming: usize,
    pub outgoing: usize,
    pub inserted: usize,
    pub existing_parents: Vec<usize>,
}

fn graph_rows<'a>(commits: impl Iterator<Item = &'a Commit>) -> Vec<GraphRow> {
    let mut lanes: Vec<&str> = Vec::new();
    // Searches can leave thousands of disconnected tips. Avoid scanning all
    // open lanes for hashes that aren't present.
    let mut active = HashSet::new();
    commits
        .map(|commit| {
            let incoming = lanes.len();
            let lane = if active.remove(commit.hash.as_str()) {
                let at = lanes.iter().position(|&s| s == commit.hash).unwrap();
                lanes.remove(at);
                at
            } else {
                incoming
            };
            let mut inserted = 0;
            let mut existing_parents = Vec::new();
            for parent in &commit.parents {
                if active.insert(parent.as_str()) {
                    lanes.insert(lane + inserted, parent);
                    inserted += 1;
                } else {
                    existing_parents.push(parent);
                }
            }
            let existing_parents = existing_parents
                .into_iter()
                .map(|parent| lanes.iter().position(|s| s == parent).unwrap())
                .collect();
            GraphRow {
                lane,
                incoming,
                outgoing: lanes.len(),
                inserted,
                existing_parents,
            }
        })
        .collect()
}

#[derive(Default)]
pub(super) struct CommitRows {
    indices: OnceCell<Vec<usize>>,
    graph: OnceCell<Vec<GraphRow>>,
}

impl Vcs {
    pub fn matching(&self, cx: &App) -> &[usize] {
        self.commit_rows.indices.get_or_init(|| {
            let q = self.search.read(cx).value().to_lowercase();
            if q.is_empty() {
                return (0..self.log.len()).collect();
            }
            self.log
                .iter()
                .enumerate()
                .filter(|(_, r)| {
                    r.subject.to_lowercase().contains(&q)
                        || r.hash.starts_with(&q)
                        || r.author.to_lowercase().contains(&q)
                        || r.body.to_lowercase().contains(&q)
                })
                .map(|(i, _)| i)
                .collect()
        })
    }

    pub fn graph(&self, cx: &App) -> &[GraphRow] {
        self.commit_rows
            .graph
            .get_or_init(|| graph_rows(self.matching(cx).iter().map(|&i| &self.log[i])))
    }
}

#[test]
fn graph_rows_account_for_merges_and_shared_parents_above_the_viewport() {
    let commit = |hash: &str, parents: &[&str]| Commit {
        hash: hash.into(),
        parents: parents.iter().map(|p| p.to_string()).collect(),
        ..Default::default()
    };
    let log = [
        commit("merge", &["left", "right"]),
        commit("right", &["base"]),
        commit("left", &["base"]),
        commit("base", &[]),
    ];
    let rows = graph_rows(log.iter());
    assert_eq!(rows[0].inserted, 2);
    assert_eq!(rows[1].lane, 1);
    let join = &rows[2];
    assert_eq!((join.lane, join.incoming, join.outgoing), (0, 2, 1));
    assert_eq!(join.existing_parents, [0]);
    assert_eq!((rows[3].lane, rows[3].outgoing), (0, 0));
}
