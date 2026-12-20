use crate::database::Grid;
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    path::Path,
    process::{Command, Stdio},
};

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Postgres,
    S3,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Source {
    pub kind: Kind,
    pub name: String,
    pub host: String,
    pub port: String,
    pub user: String,
    pub database: String,
    pub mode: String,
    #[serde(skip)]
    pub password: String,
}
impl Source {
    pub fn fields(&self) -> [&str; 7] {
        [
            &self.name,
            &self.host,
            &self.port,
            &self.user,
            &self.database,
            &self.mode,
            &self.password,
        ]
    }
    pub fn blank(kind: Kind) -> Self {
        let [name, host, port, user, database, mode] = match kind {
            Kind::Postgres => ["PostgreSQL", "localhost", "5432", "", "postgres", "prefer"],
            Kind::S3 => ["Amazon S3", "", "us-east-1", "", "", ""],
        };
        Self {
            kind,
            name: name.into(),
            host: host.into(),
            port: port.into(),
            user: user.into(),
            database: database.into(),
            mode: mode.into(),
            password: String::new(),
        }
    }
    pub fn validate(&self) -> Result<()> {
        ensure!(!self.name.trim().is_empty(), "Enter a name");
        match self.kind {
            Kind::Postgres => {
                self.port.parse::<u16>().context("Invalid port")?;
                ensure!(
                    !self.host.is_empty() && !self.database.is_empty(),
                    "Host and database required"
                );
                ensure!(
                    !self.database.contains(['=', ':']),
                    "Use a database name, not a connection string"
                );
                ensure!(
                    matches!(
                        self.mode.as_str(),
                        "disable" | "allow" | "prefer" | "require" | "verify-ca" | "verify-full"
                    ),
                    "Invalid SSL mode"
                );
            }
            Kind::S3 => {
                ensure!(
                    !self.database.is_empty() && !self.database.contains('/'),
                    "Enter a bucket name without a path"
                );
                if !self.host.is_empty() {
                    let url = url::Url::parse(&self.host)?;
                    ensure!(
                        matches!(url.scheme(), "http" | "https")
                            && url.username().is_empty()
                            && url.password().is_none()
                            && url.query().is_none()
                            && url.fragment().is_none(),
                        "Enter an HTTP(S) endpoint without credentials"
                    );
                }
            }
        }
        Ok(())
    }
    pub fn sql(&self, sql: &str, write: bool) -> Result<Grid> {
        self.validate()?;
        ensure!(
            self.kind == Kind::Postgres,
            "Select a PostgreSQL connection"
        );
        ensure!(
            !sql.trim().is_empty() && !sql.trim_start().starts_with('\\'),
            "Enter SQL, not a psql command"
        );
        let mut cmd = Command::new("psql");
        cmd.env("PGHOST", &self.host)
            .env("PGPORT", &self.port)
            .env("PGDATABASE", &self.database)
            .env("PGSSLMODE", &self.mode)
            .env("PGCONNECT_TIMEOUT", "8")
            .env("PGCLIENTENCODING", "UTF8")
            .env(
                "PGOPTIONS",
                format!(
                    "-c statement_timeout=30000 -c default_transaction_read_only={}",
                    if write { "off" } else { "on" }
                ),
            );
        if !self.user.is_empty() {
            cmd.env("PGUSER", &self.user);
        }
        if !self.password.is_empty() {
            cmd.env("PGPASSWORD", &self.password);
        }
        let out = cmd
            .args([
                "-X",
                "-w",
                "--csv",
                "--set=ON_ERROR_STOP=1",
                "--pset=null=NULL",
                "-c",
                sql,
            ])
            .stdin(Stdio::null())
            .output()
            .context("Start psql")?;
        if !out.status.success() {
            bail!("{}", String::from_utf8_lossy(&out.stderr).trim())
        }
        let mut csv = csv::Reader::from_reader(&out.stdout[..]);
        let columns = csv
            .headers()?
            .iter()
            .map(str::to_string)
            .collect::<Vec<_>>();
        let mut rows = vec![];
        for record in csv.records().take(500) {
            rows.push(
                record?
                    .iter()
                    .map(|s| s.chars().take(2048).collect())
                    .collect(),
            );
        }
        let message = if rows.is_empty() {
            String::from_utf8_lossy(&out.stdout).trim().to_owned()
        } else {
            format!(
                "{} rows{}",
                rows.len(),
                if rows.len() == 500 { " (limit)" } else { "" }
            )
        };
        Ok(Grid {
            columns,
            rows,
            message,
        })
    }
    fn aws(&self, op: &str, input: Value, file: Option<&Path>) -> Result<Value> {
        self.validate()?;
        let mut cmd = Command::new("aws");
        cmd.args([
            "--no-cli-pager",
            "--no-paginate",
            "--output",
            "json",
            "--cli-connect-timeout",
            "8",
            "--cli-read-timeout",
            "60",
        ]);
        if !self.user.is_empty() {
            cmd.arg(format!("--profile={}", self.user));
        }
        if !self.host.is_empty() {
            cmd.arg(format!("--endpoint-url={}", self.host));
        }
        if !self.port.is_empty() {
            cmd.arg(format!("--region={}", self.port));
        }
        if op == "get-object" {
            let key = input["Key"].as_str().context("Missing object key")?;
            ensure!(
                !key.starts_with("file://") && !key.starts_with("fileb://"),
                "Unsupported key prefix"
            );
            cmd.args(["s3api", op])
                .arg(format!("--bucket={}", self.database))
                .arg(format!("--key={key}"));
        } else {
            cmd.args(["s3api", op, "--cli-input-json", &input.to_string()]);
        }
        if let Some(path) = file {
            if op == "put-object" {
                cmd.arg("--body");
            }
            cmd.arg(path);
        }
        let out = cmd
            .stdin(Stdio::null())
            .output()
            .context("Start AWS CLI v2")?;
        if !out.status.success() {
            bail!("{}", String::from_utf8_lossy(&out.stderr).trim())
        }
        if out.stdout.is_empty() {
            return Ok(Value::Null);
        }
        Ok(serde_json::from_slice(&out.stdout)?)
    }
    pub fn list(&self, prefix: &str, token: Option<&str>) -> Result<Listing> {
        let mut args =
            json!({"Bucket":self.database,"Delimiter":"/","Prefix":prefix,"MaxKeys":500});
        if let Some(t) = token {
            args["ContinuationToken"] = json!(t)
        }
        let result = self.aws("list-objects-v2", args, None)?;
        Ok(parse_objects(&result, prefix))
    }
    pub fn transfer(&self, key: &str, file: &Path, upload: bool) -> Result<()> {
        let input = json!({"Bucket":self.database,"Key":key});
        if upload {
            self.aws("put-object", input, Some(file))?;
        } else {
            ensure!(
                !file.exists() && !file.is_symlink(),
                "Choose a new file to avoid overwriting data"
            );
            let temp = file.with_file_name(format!(".relay-{}", uuid::Uuid::new_v4()));
            let result = self
                .aws("get-object", input, Some(&temp))
                .and_then(|_| Ok(std::fs::hard_link(&temp, file)?));
            let _ = std::fs::remove_file(temp);
            result?;
        }
        Ok(())
    }
}
#[derive(Default)]
pub struct Listing {
    pub items: Vec<(String, String, bool)>,
    pub next: Option<String>,
}
fn size_label(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut size = bytes as f64;
    for unit in ["KiB", "MiB", "GiB", "TiB", "PiB", "EiB"] {
        size /= 1024.;
        if size < 1024. {
            return format!("{size:.1} {unit}");
        }
    }
    format!("{bytes} B")
}
fn parse_objects(v: &Value, prefix: &str) -> Listing {
    let mut items = vec![];
    for p in v["CommonPrefixes"].as_array().into_iter().flatten() {
        if let Some(key) = p["Prefix"].as_str() {
            items.push((key.into(), String::new(), true))
        }
    }
    for p in v["Contents"].as_array().into_iter().flatten() {
        if let Some(key) = p["Key"].as_str()
            && key != prefix
        {
            items.push((
                key.into(),
                p["Size"].as_u64().map(size_label).unwrap_or_default(),
                false,
            ))
        }
    }
    Listing {
        items,
        next: v["NextContinuationToken"].as_str().map(String::from),
    }
}
pub fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}
pub const SCHEMA: &str = "SELECT table_schema,table_name,table_type FROM information_schema.tables WHERE table_schema NOT IN ('pg_catalog','information_schema') ORDER BY 1,2 LIMIT 500";
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_saved_password() {
        let mut s = Source::blank(Kind::Postgres);
        s.password = "test-secret".into();
        assert!(!serde_json::to_string(&s).unwrap().contains(&s.password));
        assert_eq!(quote("a\"b"), "\"a\"\"b\"")
    }
    #[test]
    fn object_keys() {
        let v = json!({"CommonPrefixes":[{"Prefix":"a/b/"}],"Contents":[{"Key":"a/"},{"Key":"a/file name","Size":5}],"NextContinuationToken":"more"});
        let page = parse_objects(&v, "a/");
        assert_eq!(page.items[0].0, "a/b/");
        assert!(page.items[0].2);
        assert_eq!(page.items[1].0, "a/file name");
        assert_eq!(page.items[1].1, "5 B");
        assert_eq!(size_label(1536), "1.5 KiB");
        assert_eq!(size_label(5242880), "5.0 MiB");
        assert_eq!(page.next.as_deref(), Some("more"));
    }
    #[test]
    #[ignore = "uses an isolated local PostgreSQL cluster"]
    fn postgres_live() -> Result<()> {
        let mut s = Source::blank(Kind::Postgres);
        s.host = std::env::var("RELAY_TEST_SOCKET")?;
        assert!(s.sql("create table sample(id int)", false).is_err());
        s.sql("create table sample(id int)", true)?;
        assert!(s.sql(SCHEMA, false)?.rows.iter().any(|r| r[1] == "sample"));
        let grid = s.sql("select 'a,b' as value, 2", false)?;
        assert_eq!(grid.rows[0][0], "a,b");
        Ok(())
    }
}

#[test]
#[ignore = "uses the local S3 test server"]
fn s3_live() -> Result<()> {
    let mut source = Source::blank(Kind::S3);
    source.host = format!(
        "http://127.0.0.1:{}",
        std::env::var("RELAY_S3_TEST_PORT")?.parse::<u16>()?
    );
    source.database = "sample".into();
    let dir = tempfile::tempdir()?;
    let file = dir.path().join("demo.txt");
    std::fs::write(&file, "Hello")?;
    source.transfer("demo.txt", &file, true)?;
    let listing = source.list("", None)?;
    assert_eq!(listing.items[0].0, "demo.txt");
    let dest = dir.path().join("result.txt");
    source.transfer("demo.txt", &dest, false)?;
    assert_eq!(std::fs::read_to_string(dest)?, "Hello");
    Ok(())
}
