use crate::{
    block::Block512, bytes::Bytes, entry::Entry, user_info::UserInfo, *,
};

/// Represents a Single [Entry] and all its backups from a file
#[derive(Debug)]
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

    /// Changes the name field to the given name encrypted by the given [UserInfo]
    pub fn rename(&mut self, user_info: &UserInfo, name: &str) {
        let name = Block512::from_bytes(name.as_bytes());
        self.name = &name ^ user_info.get_hash();
    }

    /// Adds a new [Entry] to the [EntryFile]
    pub fn add(&mut self, entry: Entry) {
        self.entries.push(entry);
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
            0 => panic!("There should always be >=1 entry in an entry file"),
            1 => Err(String::from("Cannot remove last entry")),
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
            0 => panic!("There should always be >=1 entry in an entry file"),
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
        let mut string = self.name.as_hex() + "\ne\n";
        string += &self.entries.iter()
            .map(|entry| -> String {
                entry.to_string()
            })
            .reduce(|a, b| -> String {
                a + "\n\n\n" + &b
            })
            .unwrap();
        f.write_fmt(format_args!("{}", string))
    }
}

impl std::str::FromStr for EntryFile {
    
    type Err = ();
    
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut split = s.split("\ne\n");
        let name = split.next().ok_or(())?;
        let split = split.next().expect("Couldn't find next value in split")
            .split("\n\n\n");
        Ok(EntryFile {
            name: Block512::from_bytes(name.as_bytes()),
            entries: split.map(|entry| -> Entry {
                Entry::from_str(&entry).unwrap()
            })
            .collect::<Vec<Entry>>(),
        })
    }
}



#[cfg(test)]
mod tests {
    use crate::{block::Block512, bytes::Bytes, user_info::UserInfo};

    #[test]
    fn test_name_xor() {
        let name = "test";
        let user = UserInfo::new_from_string(String::from("test_user"), String::from("password"));
        let hidden_name = &Block512::from_bytes(name.as_bytes()) ^ user.get_hash();
        
        assert_eq!(name, (&hidden_name ^ &user.get_hash()).to_utf8_string());
    }
}