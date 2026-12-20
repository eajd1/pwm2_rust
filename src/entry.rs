use crate::{
    smsg::SMsg,
};
use std::fmt::Display;
use chrono::{Utc, DateTime};

// String form for Entry:
// <timestamp>\n\n<message>\n\n\n
#[derive(Debug, Clone)]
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
        f.write_fmt(format_args!("{:?}\n\n{}",
                self.timestamp,
                self.message.to_string()))
    }
}

impl std::str::FromStr for Entry {
    
    type Err = ();
    
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut split = s.split("\n\n");
        let timestamp = split.next().ok_or(())?;
        let message = split.next().ok_or(())?;

        return Ok(Entry {
            timestamp: timestamp.parse().map_err(|_| ())?,
            message: SMsg::from_str(&message)?,
        })
    }
}
