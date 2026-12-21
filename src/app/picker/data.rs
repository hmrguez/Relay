use super::*;
impl Ide {
    pub(super) fn data_choices(&self, mode: &Picker) -> Vec<Choice> {
        use IdeCommand::*;
        match mode {
            Picker::FilterColumn => {
                let DataView::Table(t) = &self.console.view else {
                    return vec![];
                };
                std::iter::once(None)
                    .chain(t.columns.iter().map(Some))
                    .map(|column| {
                        let current = t.request.column.as_ref() == column;
                        choice(
                            column.map_or("All columns", String::as_str),
                            if current { "Current" } else { "" },
                            Sql(DatabaseAction::FilterColumn(column.cloned())),
                        )
                    })
                    .collect()
            }
            Picker::PageSize => [25, 50, 100, 200]
                .into_iter()
                .map(|limit| {
                    choice(
                        &format!("{limit} rows"),
                        if matches!(&self.console.view, DataView::Table(t) if t.request.limit == limit) {
                            "Current"
                        } else {
                            ""
                        },
                        Sql(DatabaseAction::PageSize(limit)),
                    )
                })
                .collect(),
            Picker::Database(target) => {
                let mut items = vec![choice(
                    "Open Query Console",
                    "",
                    Sql(DatabaseAction::OpenConsole(target.clone())),
                )];
                if let DatabaseTarget::Postgres(i) = target {
                    items.push(choice(
                        "Data Source Properties…",
                        "",
                        Data(SourceAction::Form(sources::Kind::Postgres, Some(*i))),
                    ));
                }
                items
            }
            Picker::Sources => vec![
                choice(
                    "Connect to PostgreSQL…",
                    "",
                    Data(SourceAction::Form(sources::Kind::Postgres, None)),
                ),
                choice(
                    "Connect to Amazon S3…",
                    "",
                    Data(SourceAction::Form(sources::Kind::S3, None)),
                ),
                choice("Open SQLite file…", "", Sql(DatabaseAction::Connect)),
                choice("Create SQLite database…", "", Sql(DatabaseAction::Create)),
            ],
            _ => vec![],
        }
    }
}
