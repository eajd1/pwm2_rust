use crate::{
    smsg::SMsg,
};
use std::fmt::Display;
use chrono::{Utc, DateTime};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    timestamp: DateTime<Utc>,
    message: SMsg,
}

impl Entry {

    /// Creates a new [Entry]
    ///
    /// Assumes that 'message' is already encrypted,
    /// otherwise it may be saved in plain text.
    pub fn new(message: SMsg) -> Entry {
        Entry {
            timestamp: Utc::now(),
            message,
        }
    }

    pub fn new_manual(message: SMsg, timestamp: DateTime<Utc>) -> Entry {
        Entry { timestamp, message, }
    }

    /// Returns a new Entry containing the same timestamp is this one
    pub fn just_date(&self) -> Entry {
        Entry {
            timestamp: self.timestamp.clone(),
            message: SMsg::new::<String>(&String::new()),
        }
    }

    pub fn get_timestamp(&self) -> &DateTime<Utc> {
        &self.timestamp
    }

    /// Clones and returns the [SMsg]
    pub fn get_message(&self) -> SMsg {
        self.message.clone()
    }
}

impl Display for Entry {

    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("{:?}\n{}",
                self.timestamp,
                self.message.to_string()))
    }
}
