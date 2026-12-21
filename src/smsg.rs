use hmac::{Hmac, KeyInit, Mac};
use sha3::Sha3_512;

use crate::{
    block::Block512, bytes::Bytes, smsg::SMsgError::*, user_info::UserInfo,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SMsg {
    check: Option<Block512>,
    salt: Block512,
    data: Vec<Block512>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SMsgError {
    AlreadyEncrypted,
    MissingCheck,
    IncorrectKey,
    NoData,
}

impl SMsg {
    
    pub fn len(&self) -> usize {
        self.data.len()
    }

    fn from_bytes(bytes: &[u8]) -> Vec<Block512> {
        let mut vector = Vec::new();
        let mut i = 0;
        while i < bytes.len() {
            let end = if bytes.len() < i + 64 {
                i + (bytes.len() - i)
            } else {
                i + 64
            };
            vector.push(Block512::from_bytes(&bytes[i..end]));
            i += 64;
        }
        return vector;
    }

    /// String should be hexadecimal numbers seperated by newlines
    fn parse_bytes(string: &str) -> Vec<Block512> {
        let mut vector = Vec::new();
        for line in string.lines() {
            vector.push(Block512::from_hex(line));
        }
        return vector;
    }

    /// Turns [SMsg] into a text [String]
    pub fn to_utf8_string(&self) -> String {
        let mut string = String::new();
        for block in &self.data {
            string += &block.to_utf8_string();
        }
        return string;
    }

    pub fn encrypt(&mut self, user_info: &UserInfo) -> Result<(), SMsgError> {
        let (key, mac_key) = user_info.get_keys(&self.salt.to_utf8_string());

        if self.check.is_some() {
            // Check should be None (meaning it is plain text)
            return Err(AlreadyEncrypted);
        }

        // Encrypt
        self.cipher(&key);
        // Compute MAC
        self.check = self.compute_mac(&mac_key);

        Ok(())
    }

    pub fn decrypt(&mut self, user_info: &UserInfo) -> Result<(), SMsgError> {
        let (key, mac_key) = user_info.get_keys(&self.salt.to_utf8_string());

        if self.check.is_none() {
            return Err(MissingCheck);
        } else if let Some(mac) = &self.check {
            let possible_mac = self.compute_mac(&mac_key).expect("There should be data for decryption");

            // If they don't xor to 0 then they aren't equal
            // Using sum for constant time
            if (mac ^ &possible_mac).sum() == 0 {
                return Err(IncorrectKey);
            }
        }
        self.cipher(&key);
        self.check = None;

        Ok(())
    }

    /// Returns a copy of this [SMsg] decrypted
    pub fn decrypted(&self, user_info: &UserInfo) -> Result<SMsg, SMsgError> {
        let mut copy = self.clone();
        if let Err(e) = copy.decrypt(user_info) {
            return Err(e);
        } else {
            return Ok(copy);
        }
    }

    fn cipher(&mut self, key: &Block512) {
        // block increment value to ensure that different blocks with
        // the same plain text encrypt differently
        // TODO change to cbc or another alternative
        let mut i = 0;
        for value in self.data.iter_mut() {
            let hash = Block512::get_hash(&(i.to_string() + &key.as_hex()));
            *value = &hash ^ value;
            i += 1;
        }
    }

    fn compute_mac(&self, mac_key: &Block512) -> Option<Block512> {
        let mut mac = Hmac::<Sha3_512>::new_from_slice(mac_key.get_bytes())
            .expect("HMAC can take key of any size");
        let data_bytes = self.get_data_bytes()?;
        mac.update(&data_bytes);
        let mac_bytes = mac.finalize().into_bytes();
        return Some(Block512::from_bytes(mac_bytes.as_slice()));
    }

    fn get_data_bytes(&self) -> Option<Vec<u8>> {
        self.data.iter()
            .map(|v| v.get_bytes().to_vec())
            .reduce(|mut l, r| {
                l.extend(r);
                l
            })
    }
}

// Generic functions
impl SMsg {

    /// Converts a <T> into a [SMsg].
    /// Where T impls [Bytes]
    pub fn new<T: Bytes>(data: &T) -> SMsg {
        // TODO generate random salt
        SMsg {
            check: None,
            salt: Block512::from_bytes(b"Salt"),
            data: SMsg::from_bytes(&data.to_bytes()),
        }
    }

    /// Converts a [SMsg] into a <T>.
    /// Where T impls [Bytes]
    pub fn extract<T: Bytes>(&self) -> T {
        return T::from_bytes(&self.data.clone().into_iter()
            .map( // Convert Vec<Block512> to Vec<Vec<u8>>
                |x| -> Vec<u8> {
                    x.to_bytes().to_vec()
            })
            .reduce( // Collapse Vec<Vec<u8>> to Vec<u8>
                |mut l, r| {
                    l.extend(r);
                    return l;
                }                
            )
            .expect("Error extracting bytes"));
    }
}

impl std::fmt::Display for SMsg {

    /// Turns [SMsg] into a [String] of hexadecimal numbers
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut string = String::new();
        if let Some(check) = &self.check {
            string += &(check.as_hex() + "\n");
        } else {
            string += "None\n";
        }
        string += &(self.salt.to_utf8_string() + "\n");

        for block in &self.data {
            string += &(block.as_hex() + "\n");
        }
        f.write_fmt(format_args!("{}", string.trim_end()))
    }
}

impl std::str::FromStr for SMsg {
    
    type Err = ();
    
    /// Convert a hex string into [SMsg]
    ///
    /// Where each block is seperated by a new line
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut lines = s.lines();
        let check = lines.next().ok_or(())?;
        let salt = lines.next().ok_or(())?;
        let data = lines.map(|s| String::from(s))
            .reduce(|l, r| -> String {
                l + &r
            }).ok_or(())?;
        
        if data.len() > 0 {
            // String has more lines indicating there is data
            Ok(SMsg {
                check: if check == "None" { None } else { Some(Block512::from_hex(check)) },
                salt: Block512::from_bytes(salt.as_bytes()),
                data: SMsg::parse_bytes(&data),
            })
        } else {
            // String has no data
            Err(())
        }
    }
}



#[cfg(test)]
mod tests {
    use std::str::FromStr;

use super::*;

    #[test]
    fn test_string_conversion() {
        let mut smsg = SMsg::new(&Block512::from_bytes(b"test"));
        let string = smsg.to_string();
        assert_eq!(smsg, SMsg::from_str(&string).unwrap());

        let user_info = UserInfo::new();
        smsg.encrypt(&user_info).unwrap();
        let string = smsg.to_string();
        assert_eq!(smsg, SMsg::from_str(&string).unwrap());
    }
}
