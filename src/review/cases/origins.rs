use super::*;
const BASE: &str = "export function subtotal(items: Item[]) {\n const subtotal = items.reduce((sum, item) => sum + item.price, 0);\n return subtotal * 2;\n}";
#[test]
fn compares_residual_with_real_coordinates_and_keeps_both_edits() {
    let new = BASE
        .replace("subtotal(items", "total(items")
        .replace("* 2", "* 3");
    let files = || vec![file("old.ts", BASE, ""), file("new.ts", "", &new)];
    let out = build(files());
    let id = out
        .edits
        .iter()
        .position(|e| e.file == 1 && e.spans[1].lines.start == 3)
        .unwrap();
    let m = &out.origins[&id];
    assert!(m.label.contains("with edits"));
    assert!(m.rows.iter().any(|(l, r, _)| l.is_none() && *r == Some(3)));
    assert_eq!(out.edits[id].rank, 0);
    assert_eq!(out.edits[m.targets[0].unwrap()].file, 0);
    let off = Outline::build(
        files(),
        Default::default(),
        Rules {
            origins: false,
            ..Default::default()
        },
        &Default::default(),
    )
    .unwrap();
    assert!(off.origins.is_empty());
}
#[test]
fn surviving_original_is_a_copy_and_duplicate_origins_are_ambiguous() {
    let out = build(vec![
        file("a.ts", BASE, &format!("{BASE}\nlog();")),
        file("b.ts", "", BASE),
    ]);
    assert!(out.origins.values().all(|m| m.targets[0].is_none()));
    assert!(out.origins.values().any(|m| m.label.contains("copy")));
    let out = build(vec![
        file("a.ts", BASE, ""),
        file("b.ts", BASE, ""),
        file("c.ts", "", BASE),
    ]);
    assert!(out.origins.is_empty());
    assert!(out.edits.iter().any(|e| e.reason.contains("Ambiguous")));
}
#[test]
fn same_text_across_runtime_or_import_boundaries_is_never_equivalent() {
    let body = "export function renderTotal(items: Item[]) {\n const result = getTotal(items, currency);\n return result.toString();\n}";
    for (prefix, why) in [
        ("'use client';\n", "Runtime boundary"),
        ("import { getTotal } from './other';\n", "Imported bindings"),
    ] {
        let out = build(vec![
            file(
                "old.ts",
                &format!("import {{ getTotal }} from './lib';\n{body}"),
                "",
            ),
            file("new.ts", "", &format!("{prefix}{body}")),
        ]);
        let origin = out.origins.values().next().unwrap();
        assert!(origin.warning.unwrap().contains(why));
        assert!(origin.label.contains(why), "{}", origin.label);
        assert!(
            origin
                .targets
                .iter()
                .flatten()
                .all(|&id| out.edits[id].rank == 0)
        );
        assert!(out.batches.is_empty());
    }
}

#[test]
fn split_links_multiple_destinations_and_preserves_a_deleted_fallback() {
    let one = "const summary = buildInvoiceSummary(order, customer, currency);";
    let two = "const contact = extractContactDetails(profile, address, phone);";
    let out = build(vec![
        file(
            "before.ts",
            &format!("function all() {{\n {one}\n if (!summary) throw Error();\n {two}\n}}"),
            "",
        ),
        file(
            "summary.ts",
            "",
            &format!("function summary() {{\n {one}\n}}"),
        ),
        file(
            "contact.ts",
            "",
            &format!("function contact() {{\n {two}\n}}"),
        ),
    ]);
    let dest = out
        .origins
        .iter()
        .filter(|(id, _)| out.edits[**id].file == 0)
        .map(|(_, m)| m.locations[1].clone())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(dest.len(), 2);
    let guard = out
        .edits
        .iter()
        .position(|e| e.reason.starts_with("Removed guard"))
        .unwrap();
    assert_eq!(out.groups[0].members[0], guard);
    assert!(!out.origins.contains_key(&guard));
}
