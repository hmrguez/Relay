use crate::database::{Column, Grid};
use anyhow::{Context, Result, bail};
pub(super) const PREVIEW_ROWS: usize = 500;
use std::{
    io::{self, Read, Write},
    process::{Command, Stdio},
    thread,
};

const MAX_BYTES: usize = 8 * 1024 * 1024;
const MAX_ERROR: u64 = 64 * 1024;
const MAX_COLUMNS: usize = 4096;

pub(super) struct Preview {
    pub data: Vec<u8>,
    pub limited: bool,
}

// Frame psql CSV records before decoding. Quoted newlines belong to the
// current field and an escaped quote consists of two adjacent quotes.
fn preview(mut input: impl Read, records: usize) -> io::Result<Preview> {
    let mut data = Vec::new();
    let mut block = [0; 16384];
    let (mut quoted, mut columns, mut rows, mut complete) = (false, 1, 0, 0);
    'read: loop {
        let n = input.read(&mut block)?;
        if n == 0 {
            return Ok(Preview {
                data,
                limited: false,
            });
        }
        for &byte in &block[..n] {
            if data.len() == MAX_BYTES || rows == records {
                break 'read;
            }
            data.push(byte);
            match byte {
                b'"' => quoted = !quoted,
                b',' if !quoted => {
                    columns += 1;
                    if columns > MAX_COLUMNS {
                        break 'read;
                    }
                }
                b'\n' if !quoted => {
                    complete = data.len();
                    rows += 1;
                    columns = 1;
                }
                _ => {}
            }
        }
    }
    // A partial record can contain an incomplete UTF-8 character or an
    // unterminated field. Never present it as a complete row.
    data.truncate(complete);
    io::copy(&mut input, &mut io::sink())?;
    Ok(Preview {
        data,
        limited: true,
    })
}

fn diagnostics(mut input: impl Read) -> io::Result<Vec<u8>> {
    let mut data = Vec::new();
    input.by_ref().take(MAX_ERROR).read_to_end(&mut data)?;
    if io::copy(&mut input, &mut io::sink())? > 0 {
        data.extend_from_slice(b"\n[Message truncated]");
    }
    Ok(data)
}

pub(super) fn run(cmd: &mut Command, script: Option<&str>, records: usize) -> Result<Preview> {
    let mut child = cmd
        .stdin(if script.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("Start psql")?;
    let stdout = child.stdout.take().unwrap();
    let stderr = child.stderr.take().unwrap();
    let input = child.stdin.take();
    // Drain both pipes even when the preview is full. Closing stdout early
    // could interrupt a write or hide a database error after the last row.
    let (out, err, sent) = thread::scope(|scope| {
        let errors = scope.spawn(move || diagnostics(stderr));
        let send = script.map(|s| scope.spawn(move || input.unwrap().write_all(s.as_bytes())));
        let out = preview(stdout, records);
        if out.is_err() {
            let _ = child.kill();
        }
        (out, errors.join(), send.map(|worker| worker.join()))
    });
    let status = child.wait().context("Wait for psql")?;
    if !status.success() {
        let bytes = err.ok().context("Read psql diagnostics")??;
        let message = String::from_utf8_lossy(&bytes);
        if message.trim().is_empty() {
            bail!("psql exited with {status}")
        }
        bail!("{}", message.trim())
    }
    if let Some(sent) = sent {
        sent.ok().context("Send psql script")??;
    }
    Ok(out?)
}

pub(super) fn grid(out: Preview, metadata: bool) -> Result<Grid> {
    let mut data = &out.data[..];
    let mut columns: Vec<Column> = Vec::new();
    if metadata {
        // The first result is a single JSON field, even when the page is empty.
        let mut csv = csv::Reader::from_reader(data);
        let record = csv.records().next().context("Missing column data")??;
        columns = serde_json::from_str(&record[0])?;
        data = &data[csv.position().byte() as usize..];
    }
    let mut csv = csv::Reader::from_reader(data);
    let names = csv.headers()?;
    if !columns.iter().map(|c| c.name.as_str()).eq(names.iter()) {
        columns = names
            .iter()
            .map(|name| Column {
                name: name.to_string(),
                data_type: "Type unavailable".into(),
                ..Default::default()
            })
            .collect();
    }
    let mut rows = vec![];
    for record in csv.records().take(PREVIEW_ROWS) {
        rows.push(
            record?
                .iter()
                .map(|s| s.chars().take(2048).collect())
                .collect(),
        );
    }
    let message = if out.limited {
        if rows.is_empty() {
            "Query completed. The first record exceeds the preview limit.".to_owned()
        } else {
            format!("Query completed. Showing the first {} rows.", rows.len())
        }
    } else if rows.is_empty() {
        let status = String::from_utf8_lossy(data);
        let status = status.trim();
        let parts = status.split_whitespace().take(4).collect::<Vec<_>>();
        let affected = match parts.as_slice() {
            ["UPDATE" | "DELETE" | "MERGE", n] | ["INSERT", "0", n] => n.parse().ok(),
            _ => None,
        };
        if let Some(n) = affected {
            columns.clear();
            crate::database::row_count(n, true)
        } else {
            status.to_owned()
        }
    } else {
        crate::database::row_count(rows.len(), false)
    };
    Ok(Grid {
        columns,
        rows,
        message,
    })
}
