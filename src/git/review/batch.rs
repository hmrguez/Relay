use anyhow::{Context, Result, ensure};
use std::{
    io::{BufRead, BufReader, Read, Write},
    path::Path,
    process::{Child, ChildStdout, Command, Stdio},
    sync::Arc,
};

// One read-only process for all the local objects. -Z delimits both requests
// and replies with NUL so Git paths containing newlines round-trip.
pub(super) struct Batch {
    child: Child,
    reader: BufReader<ChildStdout>,
}
impl Batch {
    pub fn new(root: &Path) -> Result<Self> {
        let mut child = Command::new("git")
            .args(["cat-file", "--batch-command", "-Z"])
            .current_dir(root)
            .env("GIT_TERMINAL_PROMPT", "0")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let reader = BufReader::new(child.stdout.take().unwrap());
        Ok(Self { child, reader })
    }
    fn request(&mut self, command: &str, spec: &str) -> Result<String> {
        write!(self.child.stdin.as_mut().unwrap(), "{command} {spec}\0")?;
        let mut header = Vec::new();
        self.reader.read_until(0, &mut header)?;
        ensure!(header.pop() == Some(0), "Git could not read review objects");
        Ok(String::from_utf8(header)?)
    }
    pub fn read(&mut self, spec: &str) -> Result<Arc<str>> {
        let header = self.request("info", spec)?;
        let (hash, size) = header
            .split_once(" blob ")
            .context("Missing or non-file Git object")?;
        let len = size.parse::<usize>()?;
        ensure!(len <= 5_000_000, "File exceeds 5 MB");
        ensure!(
            self.request("contents", hash)? == header,
            "Git object changed"
        );
        let mut bytes = vec![0; len + 1];
        self.reader.read_exact(&mut bytes)?;
        ensure!(bytes.pop() == Some(0), "Incomplete Git object");
        Ok(String::from_utf8(bytes)
            .context("Not a UTF-8 text file")?
            .into())
    }
}
impl Drop for Batch {
    fn drop(&mut self) {
        self.child.stdin.take();
        let _ = self.child.wait();
    }
}
