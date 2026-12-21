use super::*;
impl Ide {
    pub(super) fn data_choices(&self, mode: &Picker) -> Vec<Choice> {
        use IdeCommand::*;
        match mode {
            Picker::PageSize => [25, 50, 100, 200]
                .into_iter()
                .map(|limit| {
                    choice(
                        &format!("{limit} rows"),
                        if self.console.page_size == limit {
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
