use serde::{Deserialize, Serialize};
use crate::{
    block::Block512, bytes::Bytes, entry::Entry, user_info::UserInfo, *,
};

/// Represents a Single [Entry] and all its backups from a file
#[derive(Debug, Serialize, Deserialize)]
pub struct EntryFile {
    name: Block512, // This should always be stored in encrypted form
    entries: Vec<Entry>,
}

impl EntryFile {

    pub fn new(user_info: &UserInfo, name: &str, entry: Entry) -> EntryFile {
        EntryFile {
            name: &Block512::from_bytes(name.as_bytes()) ^ user_info.get_hash(),
            entries: vec![entry],
        }
    }

    pub fn new_empty(user_info: &UserInfo, name: &str) -> EntryFile {
        EntryFile {
            name: &Block512::from_bytes(name.as_bytes()) ^ user_info.get_hash(),
            entries: vec![],
        }
    }

    /// Changes the name field to the given name encrypted by the given [UserInfo]
    pub fn rename(&mut self, user_info: &UserInfo, name: &str) {
        let name = Block512::from_bytes(name.as_bytes());
        self.name = &name ^ user_info.get_hash();
    }

    /// Adds a new [Entry] to the [EntryFile]
    pub fn add(&mut self, entry: Entry) {
        self.entries.push(entry);
        self.entries.sort_by_key(|item| *item.get_timestamp());
    }

    /// Removes the ith [Entry] from the latest
    ///
    /// Does NOT remove the last [Entry]
    pub fn remove(&mut self, i: usize) -> Result<(), String> {
        if i >= self.len() {
            return Err(format!("Index '{}' out of range", i));
        }
        let i = i % self.entries.len();
        match self.entries.len() {
            0 => Err(String::from("No Entries to remove")),
            n => { self.entries.remove(n - 1 - i); Ok(()) },
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Gets the ith [Entry] from the latest
    pub fn get(&self, i: usize) -> Option<Entry> {
        if i >= self.len() {
            return None;
        }
        match self.entries.len() {
            0 => None,
            n => Some(self.entries[n - 1 - i].clone()),
        }
    }

    /// Returns a vec of [Entry]ies that have the same dates as the ones
    /// in this [EntryFile] but without the data
    pub fn dates(&self) -> Vec<Entry> {
        let mut vec = vec![];
        for i in 0..self.entries.len() {
            vec.push(self.entries[i].just_date());
        }
        vec.reverse();
        return vec;
    }

    pub fn get_path(&self, user_info: &UserInfo) -> PathBuf {
        user_info.user_path().join(self.name.as_hex())
    }
}

impl std::fmt::Display for EntryFile {

    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut string = self.name.as_hex() + "\n";
        string += &self.entries.iter()
            .map(|entry| -> String {
                entry.to_string()
            })
            .reduce(|a, b| -> String {
                a + "\n\n" + &b
            })
            .unwrap();
        f.write_fmt(format_args!("{}", string))
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_name_xor() {
        let name = "test";
        let user = UserInfo::new_from_str("test_user", "test_password");
        let hidden_name = &Block512::from_bytes(name.as_bytes()) ^ user.get_hash();
        
        assert_eq!(name, (&hidden_name ^ &user.get_hash()).to_utf8_string());
    }
}
