use super::*;
#[test]
#[ignore = "Set RELAY_REPLAY to a before tree with the corresponding after/ tree"]
fn replay() {
    use std::{collections::BTreeSet, fs, path::Path, time::Instant};
    fn paths(root: &Path, dir: &Path, set: &mut BTreeSet<String>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path == root.join("after") {
                continue;
            }
            if path.is_dir() {
                paths(root, &path, set)
            } else {
                set.insert(path.strip_prefix(root).unwrap().to_str().unwrap().into());
            }
        }
    }
    let root = std::env::var("RELAY_REPLAY").unwrap();
    let root = Path::new(&root);
    let new = root.join("after");
    let mut set = BTreeSet::new();
    paths(root, root, &mut set);
    paths(&new, &new, &mut set);
    let start = Instant::now();
    let read = |path: std::path::PathBuf| {
        if path.exists() {
            fs::read_to_string(path).unwrap()
        } else {
            String::new()
        }
    };
    let out = build(
        set.iter()
            .map(|p| file(p, &read(root.join(p)), &read(new.join(p))))
            .collect(),
    );
    let totals = [0, 1].map(|i| {
        out.edits
            .iter()
            .map(|e| e.spans[i].lines.len())
            .sum::<usize>()
    });
    let origins = out
        .origins
        .values()
        .map(Arc::as_ptr)
        .collect::<BTreeSet<_>>();
    let batches = out
        .batches
        .values()
        .map(Arc::as_ptr)
        .collect::<BTreeSet<_>>();
    let mut skipped = 0;
    for (&id, batch) in &out.batches {
        assert!(batch.members.contains(&id));
        assert!(
            batch
                .members
                .iter()
                .all(|&m| out.owners[id] == out.owners[m])
        );
        if id != batch.members[0] {
            skipped += out.edits[id]
                .spans
                .iter()
                .map(|s| s.lines.len())
                .sum::<usize>()
        }
    }
    println!(
        "{} files, {:?} lines, {} groups, {} edits, {} origins, {} batches, {} deferred lines in {:?}",
        set.len(),
        totals,
        out.groups.len(),
        out.edits.len(),
        origins.len(),
        batches.len(),
        skipped,
        start.elapsed()
    );
    for g in &out.groups {
        for &id in &g.members {
            let e = &out.edits[id];
            println!(
                "{} | {} {:?} {} {:?}",
                g.title,
                out.files[e.file].path,
                e.spans.each_ref().map(|s| &s.lines),
                e.reason,
                e.links
            );
        }
    }
}
