use super::*;
use connections::SchemaRow;
impl Ide {
    pub(super) fn schema_row(&self, pos: usize, cx: &Cx) -> Stateful<Div> {
        let j = match self.data.schema_rows[pos] {
            SchemaRow::Header(j) => {
                let schema = &self.data.schema[j][0];
                let folded = self.data.collapsed.contains(schema);
                return data_row(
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
                .child(schema.clone());
            }
            SchemaRow::Relation(j) => j,
        };
        let t = &self.data.schema[j];
        let schema = &t[0];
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
        data_row(("relation", j), preview(false), 56., cx)
            .when(self.console.selected(Some(schema), &t[1]), |d| {
                d.bg(tone(SELECTED))
            })
            .child(icon(if t[2] == "VIEW" { "eye" } else { "frame" }).text_color(tone(LINK)))
            .child(div().truncate().flex_1().child(t[1].clone()))
            .child(
                click(("columns", j), preview(true), cx)
                    .child(icon("inspector").size(px(14.)))
                    .tooltip(|w, cx| Tooltip::new("Columns").build(w, cx)),
            )
    }
    pub(super) fn bucket_row(&self, pos: usize, s: &sources::Source, cx: &Cx) -> Stateful<Div> {
        if pos == 0 {
            return data_row(
                "bucket-root",
                A::Data(SourceAction::Folder(s.mode.clone())),
                24.,
                cx,
            )
            .child(icon("folder-open"))
            .child(dim(s.database.clone()));
        }
        let j = pos - 1;
        let key = &self.data.folders[j];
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
        data_row(
            ("prefix", j),
            A::Data(SourceAction::Folder(key.clone())),
            44. + 16. * depth as f32,
            cx,
        )
        .when(&self.data.prefix == key, |d| d.bg(tone(HOVER)))
        .child(
            icon(if open { "folder-open" } else { "folder" })
                .when(open, |i| i.text_color(tone(WARNING))),
        )
        .child(div().truncate().child(label.to_owned()))
    }
}
