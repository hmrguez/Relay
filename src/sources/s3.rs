#[cfg(test)]
use super::Kind;
use super::Source;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{
    path::Path,
    process::{Command, Stdio},
};

impl Source {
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
#[cfg(test)]
mod tests {
    use super::*;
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
