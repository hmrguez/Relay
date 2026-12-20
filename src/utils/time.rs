use std::time::{SystemTime, UNIX_EPOCH};
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
pub fn age(time: u64) -> String {
    let seconds = now().saturating_sub(time);
    for (n, u) in [(2592000, "mo"), (86400, "d"), (3600, "h"), (60, "m")] {
        if seconds >= n {
            return format!("{}{u}", seconds / n);
        }
    }
    "now".into()
}
