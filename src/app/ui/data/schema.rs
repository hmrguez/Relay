use super::*;
impl Ide {
    pub(super) fn schema_rows(&self, mut list: Stateful<Div>, cx: &Cx) -> Stateful<Div> {
        let mut last = None;
        for (j, t) in self.data.schema.iter().enumerate() {
            if t.len() < 3 {
                continue;
            }
            let schema = &t[0];
            let folded = self.data.collapsed.contains(schema);
            if last != Some(schema) {
                last = Some(schema);
                list = list.child(
                    data_row(
                        ("schema", j),
                        A::Data(SourceAction::Schema(schema.clone())),
                        19.,
                        cx,
                    )
                    .debug_selector(move || format!("schema-{j}"))
                    .child(icon(if folded {
                        "chevron-right"
                    } else {
                        "chevron-down"
                    }))
                    .child(icon("folder"))
                    .child(schema.clone()),
                );
            }
            if folded {
                continue;
            }
            let preview = |columns| {
                A::Sql(DatabaseAction::Preview(Relation {
                    schema: Some(schema.clone()),
                    name: t[1].clone(),
                    kind: if columns {
                        RelationKind::Columns
                    } else if t[2] == "BASE TABLE" {
                        RelationKind::Table
                    } else {
                        RelationKind::View
                    },
                }))
            };
            list = list.child(
                data_row(("relation", j), preview(false), 56., cx)
                    .when(self.console.selected(Some(schema), &t[1]), |d| {
                        d.bg(tone(SELECTED))
                    })
                    .child(
                        icon(if t[2] == "VIEW" { "eye" } else { "frame" }).text_color(tone(LINK)),
                    )
                    .child(div().truncate().flex_1().child(t[1].clone()))
                    .child(
                        click(("columns", j), preview(true), cx)
                            .child(icon("columns").size(px(14.)))
                            .tooltip(|w, cx| Tooltip::new("Columns").build(w, cx)),
                    ),
            );
        }
        list
    }
    pub(super) fn bucket_rows(
        &self,
        mut list: Stateful<Div>,
        s: &sources::Source,
        cx: &Cx,
    ) -> Stateful<Div> {
        list = list.child(
            data_row(
                "bucket-root",
                A::Data(SourceAction::Folder(s.mode.clone())),
                24.,
                cx,
            )
            .child(icon("folder-open"))
            .child(dim(s.database.clone())),
        );
        for (j, key) in self.data.folders.iter().enumerate() {
            let rel = key
                .strip_prefix(&s.mode)
                .unwrap_or(key)
                .strip_suffix('/')
                .unwrap_or(key);
            let depth = rel.matches('/').count().min(6);
            let label = rel
                .rsplit('/')
                .next()
                .filter(|s| !s.is_empty())
                .unwrap_or("/");
            let open = self.data.prefix.starts_with(key);
            list = list.child(
                data_row(
                    ("prefix", j),
                    A::Data(SourceAction::Folder(key.clone())),
                    44. + 16. * depth as f32,
                    cx,
                )
                .when(&self.data.prefix == key, |d| d.bg(tone(HOVER)))
                .child(file_icons::folders::folder_state(Path::new(label), open))
                .child(div().truncate().child(label.to_owned())),
            );
        }
        list
    }
}
