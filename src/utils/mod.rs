mod paths;
mod search;
mod time;
pub use paths::{config, home, name, stamp};
pub use search::fuzzy;
pub use time::{age, now};
