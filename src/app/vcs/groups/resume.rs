use super::*;
use std::collections::BTreeMap;

// Resume only identical file pairs and unchanged linked evidence. Use the
// operation and both source ranges, never a rendered row number or symbol alone.
impl Queue {
    pub(super) fn publish(&mut self, snapshot: Snapshot, resume: bool) {
        let new = snapshot.outline;
        let old = &self.outline;
        let prior = old
            .files
            .iter()
            .enumerate()
            .map(|(i, f)| (&f.path, i))
            .collect::<BTreeMap<_, _>>();
        let mut matched = HashMap::new();
        let mut previous = HashMap::new();
        for (i, e) in old.edits.iter().enumerate() {
            previous.insert((e.file, e.spans[0].lines.start, e.spans[1].lines.start), i);
        }
        let same = new
            .files
            .iter()
            .map(|f| {
                let &i = prior.get(&f.path)?;
                let p = &old.files[i];
                (p.status == f.status
                    && p.previous == f.previous
                    && p.source.as_ref().ok()?.text == f.source.as_ref().ok()?.text)
                    .then_some(i)
            })
            .collect::<Vec<_>>();
        for (i, e) in new.edits.iter().enumerate() {
            if let Some(file) = same[e.file]
                && let Some(&j) =
                    previous.get(&(file, e.spans[0].lines.start, e.spans[1].lines.start))
                && e.spans == old.edits[j].spans
                && e.symbol == old.edits[j].symbol
                && e.reason == old.edits[j].reason
            {
                matched.insert(j, i);
            }
        }
        let mut checked = HashSet::new();
        if resume && new.config_id == old.config_id {
            for &j in &self.checked {
                if let Some(&i) = matched.get(&j) {
                    let before = &old.edits[j].links;
                    let after = &new.edits[i].links;
                    let links_match = before.len() == after.len()
                        && before
                            .iter()
                            .zip(after)
                            .all(|((a, why), (b, now))| matched.get(a) == Some(b) && why == now);
                    let members = &old.groups[old.owners[j]].members;
                    let next = &new.groups[new.owners[i]].members;
                    if links_match
                        && (old.groups[old.owners[j]].title == "Unconnected changes"
                            || (members.len() == next.len()
                                && members
                                    .iter()
                                    .zip(next)
                                    .all(|(a, b)| matched.get(a) == Some(b))))
                    {
                        checked.insert(i);
                    }
                }
            }
        }
        self.changed = self.ready.then_some((
            new.edits.len() - matched.len(),
            self.checked.len() - checked.len(),
        ));
        self.checked = checked;
        self.visited = same
            .iter()
            .enumerate()
            .filter(|(_, j)| j.is_some_and(|j| self.visited.contains(&j)))
            .map(|(i, _)| i)
            .collect();
        let keep = self.current.and_then(|id| matched.get(&id).copied());
        self.current = keep.or_else(|| new.groups.first().map(|g| g.members[0]));
        if keep.is_none() {
            self.anchor = None
        }
        self.level = match (keep, self.level) {
            (Some(i), Level::Group(_)) => Level::Group(new.owners[i]),
            (Some(i), Level::File(_)) => Level::File(new.edits[i].file),
            _ => Level::Overview,
        };
        self.folds = Default::default();
        self.comparing = false;
        self.local = snapshot.local;
        self.outline = new;
        self.stale = false;
        self.ready = true;
        self.reveal();
    }
}
