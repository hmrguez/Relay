use super::{App, Commit, Vcs};

// Store only the changes to the lanes. Even a very wide graph needs no
// per-row copy of every passing edge, and scrolling can start at any row.
#[derive(Clone)]
pub(in crate::app) struct LogRow {
    pub index: usize,
    pub lane: usize,
    pub incoming: usize,
    pub outgoing: usize,
    pub inserted: usize,
    pub parents: Vec<usize>,
}

impl Vcs {
    pub fn matching(&self, cx: &App) -> &[LogRow] {
        self.rows
            .get_or_init(|| layout(&self.log, &self.search.read(cx).value().to_lowercase()))
    }
}

fn layout(log: &[Commit], q: &str) -> Vec<LogRow> {
    let mut lanes: Vec<&str> = vec![];
    let mut rows = vec![];
    for (index, r) in log.iter().enumerate() {
        if !(q.is_empty()
            || r.subject.to_lowercase().contains(q)
            || r.hash.starts_with(q)
            || r.author.to_lowercase().contains(q)
            || r.body.to_lowercase().contains(q))
        {
            continue;
        }
        let incoming = lanes.len();
        let lane = lanes.iter().position(|&v| v == r.hash).unwrap_or(incoming);
        if lane < incoming {
            lanes.remove(lane);
        }
        let mut inserted = 0;
        for parent in &r.parents {
            if !lanes.contains(&parent.as_str()) {
                lanes.insert(lane + inserted, parent);
                inserted += 1;
            }
        }
        let parents = lanes
            .iter()
            .enumerate()
            .filter_map(|(i, &p)| r.parents.iter().any(|a| a == p).then_some(i))
            .collect();
        rows.push(LogRow {
            index,
            lane,
            incoming,
            inserted,
            parents,
            outgoing: lanes.len(),
        });
    }
    rows
}

#[test]
fn graph_can_start_at_a_merge_parent_or_filtered_row() {
    let commit = |hash: &str, parents: &[&str]| Commit {
        hash: hash.into(),
        parents: parents.iter().map(|p| p.to_string()).collect(),
        ..Default::default()
    };
    let log = [
        commit("merge", &["a", "b"]),
        commit("a", &["c"]),
        commit("b", &["c"]),
        commit("c", &[]),
    ];
    let rows = layout(&log, "");
    assert_eq!(rows[0].parents, [0, 1]);
    let row = &rows[2];
    assert_eq!(
        (row.lane, row.incoming, row.outgoing, row.inserted),
        (1, 2, 1, 0)
    );
    assert_eq!(row.parents, [0]);
    let filtered = layout(&log, "b");
    assert_eq!((filtered[0].index, filtered[0].incoming), (2, 0));
}
