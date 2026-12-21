use crate::utils::name;
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};
pub fn auto_reveal(root: &Path, file: &Path) -> bool {
    file.strip_prefix(root).is_ok_and(|relative| {
        !relative.ancestors().skip(1).any(|p| {
            excluded(p)
                || matches!(
                    p.file_name().and_then(|n| n.to_str()),
                    Some("vendor" | ".venv" | "site-packages" | ".pnpm" | ".yarn" | "Pods")
                )
        })
    })
}
pub fn excluded(path: &Path) -> bool {
    matches!(
        path.file_name().and_then(|s| s.to_str()),
        Some(
            "node_modules"
                | "target"
                | "dist"
                | ".git"
                | ".next"
                | ".wrangler"
                | ".vinext"
                | ".build"
                | "build"
                | "coverage"
                | ".cache"
        )
    )
}
pub fn tree(root: &Path, open: &HashSet<PathBuf>, show_git: bool) -> Vec<(PathBuf, usize, bool)> {
    fn add(
        p: &Path,
        depth: usize,
        open: &HashSet<PathBuf>,
        show_git: bool,
        list: &mut Vec<(PathBuf, usize, bool)>,
    ) {
        let dir = p.is_dir();
        list.push((p.to_owned(), depth, dir));
        if !dir || !open.contains(p) || depth > 40 {
            return;
        }
        let mut items: Vec<_> = fs::read_dir(p)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| match name(p).as_str() {
                ".git" => show_git && p.is_dir(),
                ".DS_Store" => false,
                _ => true,
            })
            .collect();
        items.sort_by_cached_key(|p| (!p.is_dir(), name(p).to_lowercase().replace('.', "!")));
        for item in items {
            add(&item, depth + 1, open, show_git, list)
        }
    }
    let mut list = vec![];
    add(root, 0, open, show_git, &mut list);
    list
}
pub fn index(root: &Path) -> Vec<PathBuf> {
    ignore::WalkBuilder::new(root)
        .hidden(false)
        .filter_entry(|e| e.depth() == 0 || !excluded(e.path()))
        .build()
        .flatten()
        .filter(|e| e.file_type().is_some_and(|t| t.is_file()))
        .map(|e| e.into_path())
        .take(100000)
        .collect()
}

#[test]
fn reveal_skips_dependency_trees_relative_to_the_open_project() {
    let root = Path::new("/app");
    for relative in [
        "node_modules/pkg/src/a.js",
        "web/node_modules/x/index.d.ts",
        "vendor/lib/main.go",
        "target/debug/main.rs",
    ] {
        assert!(!auto_reveal(root, &root.join(relative)));
    }
    assert!(auto_reveal(root, &root.join("src/nested/lib.ts")));
    assert!(auto_reveal(
        Path::new("/app/node_modules/pkg"),
        Path::new("/app/node_modules/pkg/index.ts")
    ));
}

#[test]
fn git_folder_visibility_only_changes_the_tree() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let git = root.join(".git");
    fs::create_dir(&git).unwrap();
    let head = git.join("HEAD");
    fs::write(&head, "ref: refs/heads/main").unwrap();
    fs::write(root.join(".DS_Store"), "").unwrap();
    let open = HashSet::from([root.to_owned(), git.clone()]);
    assert_eq!(tree(root, &open, false).len(), 1);
    let shown = tree(root, &open, true);
    assert_eq!(shown.len(), 3);
    assert_eq!(shown[1], (git, 1, true));
    assert_eq!(shown[2], (head.clone(), 2, false));
    assert!(!index(root).contains(&head));
    assert!(!auto_reveal(root, &head));
}
