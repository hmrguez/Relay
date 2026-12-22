use serde_json::Value;

// Accept model names and IDs, never arbitrary terminal or command output.
pub fn label(raw: &str) -> Option<String> {
    let raw = raw.trim().trim_matches('`');
    let raw = raw.strip_suffix(" (default)").unwrap_or(raw);
    let extended = raw
        .strip_suffix(" (1M context)")
        .or_else(|| raw.strip_suffix("[1m]"));
    let raw = extended.unwrap_or(raw);
    if raw.is_empty() || raw.len() > 80 {
        return None;
    }
    let id = raw.strip_prefix("claude-").unwrap_or(raw);
    let mut parts = id.split(['-', ' ']);
    let family = match parts.next()?.to_ascii_lowercase().as_str() {
        "opus" => "Opus",
        "sonnet" => "Sonnet",
        "haiku" => "Haiku",
        "fable" => "Fable",
        _ => {
            return raw
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.:/".contains(&b))
                .then(|| raw.to_owned());
        }
    };
    let mut name = family.to_owned();
    for (i, part) in parts.enumerate() {
        if part.len() == 8 && part.bytes().all(|b| b.is_ascii_digit()) {
            break; // dated API model ID
        }
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
            return None;
        }
        name.push(if i == 0 { ' ' } else { '.' });
        name.push_str(part);
    }
    if extended.is_some() {
        name.push_str(" (1M)");
    }
    Some(name)
}

pub(super) fn from_record(record: &Value) -> Option<String> {
    if record["isSidechain"] == true || record["isMeta"] == true {
        return None;
    }
    let message = &record["message"];
    match record["type"].as_str()? {
        "assistant" => label(message["model"].as_str()?),
        "user" => {
            let result = message["content"]
                .as_str()?
                .strip_prefix("<local-command-stdout>Set model to `")?;
            label(result.split_once('`')?.0)
        }
        _ => None,
    }
}
