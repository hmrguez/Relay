use super::*;
use crate::language::{Workspace, for_path};
use gpui_component::input::Rope;
use std::{
    fs,
    time::{Duration, Instant},
};

fn refresh(
    cache: &mut Cache,
    doc: &crate::language::Document,
    source: Option<&str>,
) -> BTreeSet<String> {
    if let Some(text) = source {
        doc.update(text.into());
    }
    futures::executor::block_on(cache.refresh("tsx", source.map(Rope::from), doc.jsx_resolver()))
}

#[test]
fn client_resolution() {
    register();
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let page = root.join("page.tsx");
    let button = root.join("button.tsx");
    let server = root.join("server.tsx");
    fs::write(
        root.join("tsconfig.json"),
        r#"{"compilerOptions":{"jsx":"preserve","paths":{"@/*":["./*"]}}}"#,
    )
    .unwrap();
    let export = "export function Button(){return <button/>}";
    fs::write(&button, format!("'use client';\n{export}")).unwrap();
    fs::write(&server, export).unwrap();
    let source = "import {Button as Click} from '@/button';\nimport {Button} from './server';\nexport const Page=()=> <>🚲<Click/><Button/><Click/></>";
    fs::write(&page, source).unwrap();
    let mut ws = Workspace::default();
    let doc = ws
        .open(&root, &page, source, for_path(&page))
        .unwrap()
        .unwrap();
    let mut cache = Cache::default();
    let clients = BTreeSet::from(["Click".to_owned()]);
    assert_eq!(refresh(&mut cache, &doc, Some(source)), clients);
    assert_eq!(cache.requests, 2);
    let edit = source.replace("🚲", "title");
    assert_eq!(refresh(&mut cache, &doc, Some(&edit)), clients);
    assert_eq!(cache.requests, 2);
    fs::write(&button, export).unwrap();
    assert!(refresh(&mut cache, &doc, None).is_empty());
    assert_eq!(cache.requests, 2);
    fs::write(&button, format!("\"use client\";\n{export}")).unwrap();
    assert_eq!(refresh(&mut cache, &doc, None), clients);
    let rebound = edit.replace("@/button", "./server");
    assert!(refresh(&mut cache, &doc, Some(&rebound)).is_empty());
    assert_eq!(cache.requests, 3);
}

#[test]
#[ignore]
fn jsx_benchmark_resolver() {
    register();
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let page = root.join("page.tsx");
    fs::write(
        root.join("tsconfig.json"),
        r#"{"compilerOptions":{"jsx":"preserve"}}"#,
    )
    .unwrap();
    let mut source = String::new();
    for i in 0..12 {
        let directive = if i % 2 == 0 { "'use client';" } else { "" };
        fs::write(
            root.join(format!("c{i}.tsx")),
            format!("{directive}\nexport default function C{i}(){{return <button/>}}"),
        )
        .unwrap();
        source += &format!("import C{i} from './c{i}';\n");
    }
    source += "export const Page=()=> <>\n";
    for i in 0..1000 {
        source += &format!("  <div>item <C{} title='x'/></div>\n", i % 12);
    }
    source += "</>";
    fs::write(&page, &source).unwrap();
    let mut ws = Workspace::default();
    let start = Instant::now();
    let doc = ws
        .open(&root, &page, &source, for_path(&page))
        .unwrap()
        .unwrap();
    let mut cache = Cache::default();
    let clients = refresh(&mut cache, &doc, Some(&source));
    assert_eq!(clients.len(), 6);
    println!(
        "Cold server + 12 lookups: {:?}, {} requests",
        start.elapsed(),
        cache.requests
    );
    let mut warm = vec![];
    let mut poll = vec![];
    let mut cpu = Duration::ZERO;
    for _ in 0..40 {
        let text = Rope::from(source.as_str());
        let start = Instant::now();
        let before = super::bench::cpu_time();
        assert_eq!(
            futures::executor::block_on(cache.refresh("tsx", Some(text), doc.jsx_resolver())),
            clients
        );
        cpu += super::bench::cpu_time() - before;
        warm.push(start.elapsed());
        let start = Instant::now();
        assert_eq!(refresh(&mut cache, &doc, None), clients);
        poll.push(start.elapsed());
    }
    super::bench::report("warm scan", &mut warm);
    super::bench::report("dependency check", &mut poll);
    println!(
        "CPU per warm scan: {:?}, {} extra requests",
        cpu / 40,
        cache.requests - 12
    );
    assert_eq!(cache.requests, 12);
}
