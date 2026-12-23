use super::*;

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Decision {
    #[default]
    Comment,
    Approve,
    Changes,
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Anchor {
    pub path: String,
    pub left: bool,
    pub line: usize,
}

pub enum Submission {
    Review {
        decision: Decision,
        body: String,
        notes: Vec<(Anchor, String)>,
    },
    Reply(u64, String),
}

impl Submission {
    fn payload(&self, pull: &Pull) -> Result<(String, Value)> {
        let prefix = format!("repos/{}/pulls/{}", pull.repo()?, pull.number);
        match self {
            Self::Reply(id, body) => {
                ensure!(!body.trim().is_empty(), "Enter a reply");
                Ok((
                    format!("{prefix}/comments/{id}/replies"),
                    json!({"body":body}),
                ))
            }
            Self::Review {
                decision,
                body,
                notes,
            } => {
                let event = match decision {
                    Decision::Approve => "APPROVE",
                    Decision::Changes => "REQUEST_CHANGES",
                    Decision::Comment => "COMMENT",
                };
                if *decision != Decision::Approve && notes.is_empty() {
                    ensure!(
                        !body.trim().is_empty(),
                        "Enter a review or add a line comment"
                    )
                }
                if *decision == Decision::Changes {
                    ensure!(
                        !body.trim().is_empty(),
                        "Explain the changes you’re requesting"
                    )
                }
                let comments=notes.iter().map(|(anchor,text)|json!({
                    "path":anchor.path,"line":anchor.line,"side":if anchor.left {"LEFT"}else{"RIGHT"},"body":text
                })).collect::<Vec<_>>();
                let mut payload =
                    json!({"event":event,"commit_id":pull.head_ref_oid,"comments":comments});
                if !body.trim().is_empty() {
                    payload["body"] = json!(body)
                }
                Ok((format!("{prefix}/reviews"), payload))
            }
        }
    }

    pub fn send(self, root: &Path, pull: &Pull) -> Result<()> {
        let (endpoint, payload) = self.payload(pull)?;
        let path = format!("repos/{}/pulls/{}", pull.repo()?, pull.number);
        let current: Value = serde_json::from_slice(&gh(
            root,
            &["api", &path, "--hostname", "github.com"],
            None,
        )?)?;
        ensure!(current["state"] == "open", "This pull request is closed");
        ensure!(
            current["head"]["sha"] == pull.head_ref_oid
                && current["base"]["sha"] == pull.base_ref_oid
                && current["base"]["ref"] == pull.base_ref_name,
            "The pull request changed. Refresh and check the new diff before submitting."
        );
        gh(
            root,
            &[
                "api",
                &endpoint,
                "--hostname",
                "github.com",
                "--method",
                "POST",
                "--silent",
            ],
            Some(payload),
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pull() -> Pull {
        serde_json::from_value(json!({"title":"Test","url":"https://github.com/example/project/pull/42","number":42,"isDraft":false,
            "baseRefOid":"base","headRefOid":"head","baseRefName":"main","headRefName":"topic"})).unwrap()
    }
    #[test]
    fn reviews_pin_head_and_distinguish_sides() {
        let notes = [true, false]
            .into_iter()
            .map(|left| {
                (
                    Anchor {
                        path: "file.rs".into(),
                        line: 42,
                        left,
                    },
                    "@literal".to_string(),
                )
            })
            .collect();
        let (endpoint, data) = Submission::Review {
            decision: Decision::Comment,
            body: String::new(),
            notes,
        }
        .payload(&pull())
        .unwrap();
        assert_eq!(endpoint, "repos/example/project/pulls/42/reviews");
        assert_eq!(data["commit_id"], "head");
        assert_eq!(data["comments"][0]["side"], "LEFT");
        assert_eq!(data["comments"][1]["side"], "RIGHT");
        assert_eq!(data["comments"][1]["body"], "@literal");
        assert!(data.get("body").is_none());
    }
    #[test]
    fn decisions_and_replies_are_explicit() {
        let review = |decision, body: &str| {
            Submission::Review {
                decision,
                body: body.into(),
                notes: vec![],
            }
            .payload(&pull())
        };
        assert!(review(Decision::Comment, " ").is_err());
        assert!(review(Decision::Changes, "").is_err());
        assert_eq!(
            review(Decision::Changes, "why").unwrap().1["event"],
            "REQUEST_CHANGES"
        );
        assert_eq!(review(Decision::Approve, "").unwrap().1["event"], "APPROVE");
        let (endpoint, body) = Submission::Reply(123, "reply".into())
            .payload(&pull())
            .unwrap();
        assert_eq!(
            endpoint,
            "repos/example/project/pulls/42/comments/123/replies"
        );
        assert_eq!(body, json!({"body":"reply"}));
    }
}
