use super::{RunConfig, manifest};
use serde::Deserialize;
use std::{
    fs,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};
use tempfile::TempDir;

mod command;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Runner {
    Jest,
    Cypress,
}

#[derive(Clone, Copy, PartialEq, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Passed,
    Failed,
    #[serde(other)]
    Skipped,
}

#[derive(Deserialize)]
pub struct Case {
    pub name: String,
    pub status: Status,
    pub duration: Option<f64>,
    pub line: Option<u32>,
    #[serde(default)]
    pub error: String,
    #[serde(default)]
    pub suite: bool,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Suite {
    pub file: PathBuf,
    pub cases: Vec<Case>,
    pub reset: bool,
}

impl Suite {
    pub fn failed(&self) -> bool {
        self.cases.iter().any(|c| c.status == Status::Failed)
    }
}

// One private directory per invocation. Both reporters append one JSON line
// per completed file, separate from the human-readable terminal stream.
pub struct Reporter {
    dir: TempDir,
    cwd: PathBuf,
    offset: u64,
    pub runner: Runner,
}

impl Reporter {
    pub fn new(runner: Runner, cwd: &Path) -> std::io::Result<Self> {
        let dir = tempfile::Builder::new().prefix("relay-tests-").tempdir()?;
        let source = match runner {
            Runner::Jest => include_str!("results/jest.cjs"),
            Runner::Cypress => include_str!("results/cypress.cjs"),
        };
        fs::write(dir.path().join("relay.cjs"), source)?;
        Ok(Self {
            dir,
            cwd: cwd.canonicalize()?,
            runner,
            offset: 0,
        })
    }

    pub fn read(&mut self) -> Vec<Suite> {
        let mut buf = Vec::new();
        let Ok(mut file) = fs::File::open(self.dir.path().join("results.jsonl")) else {
            return vec![];
        };
        if file.seek(SeekFrom::Start(self.offset)).is_err()
            || file.take(32 * 1024 * 1024).read_to_end(&mut buf).is_err()
        {
            return vec![];
        }
        let mut suites = Vec::new();
        for row in buf.split_inclusive(|&byte| byte == b'\n') {
            if !row.ends_with(b"\n") {
                break;
            }
            self.offset += row.len() as u64;
            let Ok(mut suite) = serde_json::from_slice::<Suite>(row) else {
                continue;
            };
            if suite.reset {
                suites.push(suite);
                continue;
            }
            if suite.file.as_os_str().is_empty() || suite.cases.is_empty() {
                continue;
            }
            let file = self.cwd.join(&suite.file);
            suite.file = file.canonicalize().unwrap_or(file);
            let name = suite.file.file_name().unwrap_or_default().to_string_lossy();
            for case in &mut suite.cases {
                case.error = clean(&case.error);
                // Jest locations point to the declaration. Prefer the actual
                // assertion frame, including webpack paths in Cypress.
                case.line = case
                    .error
                    .lines()
                    .find_map(|line| {
                        let (_, suffix) = line.rsplit_once(&format!("{name}:"))?;
                        suffix.split(':').next()?.parse().ok()
                    })
                    .or(case.line);
            }
            suites.push(suite);
        }
        suites
    }
}

fn clean(text: &str) -> String {
    let mut result = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' && chars.next_if_eq(&'[').is_some() {
            chars.find(|c| ('@'..='~').contains(c));
        } else if !c.is_control() || matches!(c, '\n' | '\t') {
            result.push(c);
        }
    }
    result
}
