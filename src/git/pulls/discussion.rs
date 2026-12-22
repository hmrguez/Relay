use super::*;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Discussion {
    pub body: String,
    pub viewer_did_author: bool,
    pub title: String,
    pub head_ref_name: String,
    pub base_ref_name: String,
    pub is_draft: bool,
    pub changed_files: usize,
    pub head_ref_oid: String,
    pub base_ref_oid: String,
    pub comments: Vec<Comment>,
    pub reviews: Vec<Comment>,
    pub review_threads: Vec<Thread>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Thread {
    pub path: String,
    pub line: Option<usize>,
    pub original_line: Option<usize>,
    pub diff_side: String,
    pub is_outdated: bool,
    pub is_resolved: bool,
    pub comments: Vec<Comment>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    pub author: Option<Author>,
    pub body: String,
    pub created_at: String,
    pub state: Option<String>,
    pub database_id: Option<u64>,
}

const FIELDS: &str = r#"body title isDraft headRefName baseRefName viewerDidAuthor changedFiles headRefOid baseRefOid
comments(first:100,after:$comments){pageInfo{endCursor hasNextPage} nodes{author{login} body createdAt}}
reviews(first:100,after:$reviews){pageInfo{endCursor hasNextPage} nodes{author{login} body createdAt state}}
reviewThreads(first:50,after:$reviewThreads){pageInfo{endCursor hasNextPage} nodes{
    id path line originalLine diffSide isOutdated isResolved
    comments(first:50){pageInfo{endCursor hasNextPage} nodes{author{login} body createdAt databaseId}}
}}"#;

fn more(connection: &Value) -> Option<&str> {
    let page = &connection["pageInfo"];
    if page["hasNextPage"] == true {
        page["endCursor"].as_str()
    } else {
        None
    }
}

fn thread_comments(root: &Path, thread: &mut Value) -> Result<()> {
    let mut comments = thread["comments"].take();
    let mut all = Vec::new();
    loop {
        all.append(
            comments["nodes"]
                .as_array_mut()
                .context("Missing review comments")?,
        );
        let Some(cursor) = more(&comments) else { break };
        let input = json!({"query":r#"query($id:ID!,$cursor:String!){node(id:$id){...on PullRequestReviewThread{
            comments(first:100,after:$cursor){pageInfo{endCursor hasNextPage} nodes{author{login} body createdAt databaseId}}
        }}}"#,"variables":{"id":thread["id"],"cursor":cursor}});
        let mut data: Value = serde_json::from_slice(&gh(
            root,
            &["api", "graphql", "--hostname", "github.com"],
            Some(input),
        )?)?;
        comments = data["data"]["node"]["comments"].take();
    }
    thread["comments"] = Value::Array(all);
    Ok(())
}

pub fn read(root: &Path, pull: &Pull) -> Result<Discussion> {
    let query = format!(
        r#"query($owner:String!,$name:String!,$number:Int!,$comments:String,$reviews:String,$reviewThreads:String){{
        repository(owner:$owner,name:$name){{pullRequest(number:$number){{{FIELDS}}}}}
    }}"#
    );
    let mut vars = json!({"number":pull.number});
    let mut result = Value::Null;
    let mut active = vec!["comments", "reviews", "reviewThreads"];
    while !active.is_empty() {
        let mut data = graphql(root, pull.repo()?, &query, vars.clone())?;
        let pr = &mut data["pullRequest"];
        if result.is_null() {
            result = pr.clone();
            for key in &active {
                result[*key] = json!([])
            }
        }
        ensure!(
            result["headRefOid"] == pr["headRefOid"],
            "Pull request changed. Refresh to continue."
        );
        for key in &active {
            let page = &mut pr[*key];
            let nodes = page["nodes"]
                .as_array_mut()
                .context("Missing pull request data")?;
            if *key == "reviewThreads" {
                for thread in nodes.iter_mut() {
                    thread_comments(root, thread)?
                }
            }
            result[*key].as_array_mut().unwrap().append(nodes);
            vars[*key] = json!(more(page));
        }
        active.retain(|key| !vars[*key].is_null());
    }
    Ok(serde_json::from_value(result)?)
}
