use super::*;
fn file(path: &str, old: &str, new: &str) -> File {
    File {
        path: path.into(),
        previous: None,
        status: "M".into(),
        source: Comparison::new(old.into(), new.into())
            .map(Arc::new)
            .map_err(|e| e.to_string()),
    }
}
fn build(files: Vec<File>) -> Outline {
    crate::language::register_syntax();
    let out = Outline::build(
        files,
        Configs::default(),
        Rules::default(),
        &Default::default(),
    )
    .unwrap();
    let mut ids = out
        .groups
        .iter()
        .flat_map(|g| g.members.iter().copied())
        .collect::<Vec<_>>();
    ids.sort_unstable();
    assert_eq!(ids, (0..out.edits.len()).collect::<Vec<_>>());
    for (i, f) in out.files.iter().enumerate() {
        let spans = out
            .edits
            .iter()
            .filter(|e| e.file == i)
            .map(|e| e.spans.clone())
            .collect::<Vec<_>>();
        assert!(!spans.is_empty());
        if let Ok(c) = &f.source
            && spans[0].iter().any(|s| !s.lines.is_empty())
        {
            assert!(c.covered(&spans))
        }
    }
    out
}
#[test]
fn routes_effects_and_deleted_guards_lead_their_own_flows() {
    let source = format!(
        "export function POST() {{\n{}  db.create();\n  return true;\n}}\nexport function DELETE() {{\n  db.delete();\n}}\n",
        "  log();\n".repeat(300)
    );
    let out = build(vec![
        file("app/(shop)/@panel/orders/[id]/route.ts", "", &source),
        file(
            "src/check.ts",
            "function check() {\n  if (!authorized) throw Error();\n  return 1;\n}",
            "function check() {\n  return 1;\n}",
        ),
        file("other.rs", "a", "b"),
        file("image", "", "\0"),
        file("empty", "", ""),
    ]);
    let group = out
        .groups
        .iter()
        .find(|g| g.title == "POST · route /orders/[id]")
        .unwrap();
    assert!(group.members.len() > 300);
    assert_eq!(out.edits[group.members[0]].target(), Some((false, 302)));
    assert!(out.groups.iter().any(|g| g.title.starts_with("DELETE")));
    let guard = out.edits.iter().find(|e| e.symbol == "check").unwrap();
    assert_eq!(guard.target(), Some((true, 2)));
    assert_eq!(guard.rank, 0);
    assert_eq!(out.edits.last().unwrap().target(), None);
}
#[test]
fn resolved_aliases_and_deleted_calls_link_without_merging_shadowed_names() {
    let out = build(vec![
        file(
            "src/service.ts",
            "export function save() { return 1 }",
            "export function save() { return 2 }",
        ),
        file(
            "src/index.ts",
            "",
            "export { save as run } from './service'",
        ),
        file(
            "tsconfig.json",
            "",
            r#"{"compilerOptions":{"paths":{"@/*":["src/*"]}}}"#,
        ),
        file(
            "caller.test.ts",
            "",
            "import { run as doIt } from '@/index'\ntest('writes',()=> doIt())",
        ),
        file(
            "shadow.ts",
            "",
            "import { save } from './src/service'\nfunction foo(save:()=>void) { save() }",
        ),
        file(
            "old.ts",
            "import { save } from './src/service'\nfunction old() { save() }",
            "",
        ),
    ]);
    let links = &out.edits[0].links;
    assert_eq!(links.len(), 2, "{links:?}");
    assert!(links.iter().any(|(_, r)| r.contains("calls doIt · new L2")));
    assert!(links.iter().any(|(_, r)| r.contains("calls save · old L2")));
    assert!(links.iter().all(|(id, _)| out.owners[*id] == out.owners[0]));
}
#[test]
fn hook_identity_uncertain_syntax_and_client_edges_stay_expanded() {
    let out = build(vec![
        file(
            "view.tsx",
            "",
            "'use client';\nimport {send} from './api';\nexport function View() {\n useEffect(()=>send(),[]);\n useEffect(()=>log(),[]);\n return <p>a b</p>\n}",
        ),
        file(
            "api.ts",
            "",
            "'use server';\nexport function send() { return 1 }",
        ),
        file("broken.ts", "", "function oops( {"),
    ]);
    let hooks = out
        .edits
        .iter()
        .enumerate()
        .filter(|(_, e)| e.symbol == "useEffect")
        .collect::<Vec<_>>();
    assert_eq!(hooks.len(), 2);
    assert_ne!(out.owners[hooks[0].0], out.owners[hooks[1].0]);
    assert!(hooks[0].1.reason.contains("boundary"));
    assert!(out.edits.last().unwrap().reason.contains("incomplete"));
}

mod replay;
#[test]
fn next_links_are_context_and_multiline_props_keep_their_source() {
    let out = build(vec![
        file(
            "app/layout.tsx",
            "",
            "export default function Layout(){return null}",
        ),
        file(
            "app/(shop)/page.tsx",
            "",
            "import {Footer} from '../../footer';\nexport default function Page(){\n cacheTag('items');\n return <Footer\n  canRefund={true} />;\n}",
        ),
        file(
            "footer.tsx",
            "",
            "'use client';\nexport function Footer(){return null}",
        ),
        file(
            "actions.ts",
            "",
            "export function update(){revalidateTag('items')}",
        ),
        file("package.json", "", r#"{"dependencies":{"next":"^15"}}"#),
    ]);
    let links = out
        .edits
        .iter()
        .flat_map(|e| &e.links)
        .map(|(_, why)| why.as_str())
        .collect::<Vec<_>>();
    for text in [
        "Same tag items",
        "Layout for page /",
        "passes canRefund to Footer · new L5",
    ] {
        assert!(links.iter().any(|why| why.contains(text)), "{links:?}");
    }
    assert!(out.edits.iter().any(|e| e.reason.contains("Next.js ^15")));
    let owners = out
        .edits
        .iter()
        .enumerate()
        .filter(|(_, e)| matches!(e.symbol.as_str(), "Footer" | "Layout" | "Page" | "update"))
        .map(|(i, _)| out.owners[i])
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(owners.len(), 4);
}
#[test]
fn disabling_rules_still_accounts_for_every_operation_and_stops_pending_analysis() {
    let files = || {
        vec![file(
            "app/new/route.ts",
            "",
            "export function POST(){\n db.create();\n return 1;\n}",
        )]
    };
    let rules = Rules {
        syntax: false,
        react: false,
        links: false,
        next: false,
        prioritize: false,
        ..Rules::default()
    };
    let out = Outline::build(files(), Configs::default(), rules, &Default::default()).unwrap();
    assert_eq!(out.edits.len(), 1);
    assert_eq!(out.edits[0].spans[1].lines, 1..5);
    assert!(out.edits[0].symbol.is_empty());
    assert_eq!(out.groups[0].title, "route.ts");
    assert!(Outline::build(files(), Configs::default(), rules, &true.into()).is_err());
}
mod origins;
mod patterns;
