use super::*;
impl Ide {
    pub(super) fn git_choices(&self, mode: &Picker) -> Vec<Choice> {
        use IdeCommand::*;
        match mode {
            Picker::GitRevision(hash) => revision_choices(hash),
            Picker::Messages => self
                .vcs
                .log
                .iter()
                .map(|r| {
                    choice(
                        &r.subject,
                        &r.author,
                        Git(GitAction::Message(
                            format!("{}\n\n{}", r.subject, r.body).trim().into(),
                        )),
                    )
                })
                .collect(),
            Picker::GitFilter(label) => {
                let mut a = vec![choice(
                    "Clear filters",
                    "",
                    Git(GitAction::Filter(Default::default())),
                )];
                let mut entries = match *label {
                    "Branch" => self.vcs.repo.branches.clone(),
                    "User" => self.vcs.log.iter().map(|r| r.author.clone()).collect(),
                    "Date" => {
                        for (title, since) in LOG_DATES {
                            let mut f = self.vcs.filter.clone();
                            f.since = since.into();
                            a.push(choice(title, label, Git(GitAction::Filter(f))));
                        }
                        return a;
                    }
                    _ => return a,
                };
                entries.sort();
                entries.dedup();
                for entry in entries {
                    let mut f = self.vcs.filter.clone();
                    if *label == "Branch" {
                        f.branch = entry.clone();
                        f.lines = None;
                    } else {
                        f.author = entry.clone();
                    }
                    a.push(choice(&entry, label, Git(GitAction::Filter(f))))
                }
                a
            }
            _ => vec![],
        }
    }
}
fn revision_choices(hash: &str) -> Vec<Choice> {
    use IdeCommand::*;
    use git::Operation as Op;
    vec![
        choice(
            "Copy Revision Number",
            &hash[..8],
            Git(GitAction::Copy(hash.to_owned())),
        ),
        choice(
            "Show History up to Here",
            "",
            Git(GitAction::Filter(git::Filter {
                branch: hash.to_owned(),
                ..Default::default()
            })),
        ),
        choice(
            "Checkout Revision…",
            "Detached HEAD",
            Git(GitAction::Run(Op::Detach(hash.to_owned()))),
        ),
        choice(
            "Cherry-Pick…",
            "",
            Git(GitAction::Run(Op::CherryPick(hash.to_owned()))),
        ),
        choice(
            "Revert Commit…",
            "",
            Git(GitAction::Run(Op::Revert(hash.to_owned()))),
        ),
    ]
}
