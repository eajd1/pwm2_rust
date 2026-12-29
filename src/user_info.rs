use crate::{
    *,
    block::Block512,
};
use std::fmt::Display;
use hkdf::Hkdf;
use sha3::Sha3_512;

#[derive(Debug)]
pub struct UserInfo {
    username: String,
    hash: Block512,
}

impl UserInfo {

    pub fn new() -> UserInfo {
        let mut username = get_input("Enter Username: ");
        while username.is_empty() || username.len() > 64 {
            if username.is_empty() {
                println!("Username cannot be empty!");
            } else {
                println!("Username too long!");
            }
            username = get_input("Enter Username: ");
        }
        let hash = Block512::get_hash(&(get_confirm_password() + &username));
        let user_info = UserInfo {
            username,
            hash,
        };

        create_dir(&user_info.user_path());
        return user_info;
    }

    pub fn new_from_str(username: &str, password: &str) -> UserInfo {
        UserInfo {
            username: String::from(username),
            hash: Block512::get_hash(&(String::from(password) + username))
        }
    }

    pub fn get_keys(&self, salt: &str) -> (Block512, Block512) {
        let hkdf: hkdf::GenericHkdf<hmac::Hmac<Sha3_512>> =
            Hkdf::<Sha3_512>::new(Some(salt.as_bytes()), self.hash.get_bytes());
        let mut key = Block512::new();
        hkdf.expand(b"key-for-encryption", key.get_mut_bytes())
            .expect("64 us valid length for Sha3_512 to output");
        let mut mac_key = Block512::new();
        hkdf.expand(b"key-for-authentication", mac_key.get_mut_bytes())
            .expect("64 us valid length for Sha3_512 to output");
        return (key, mac_key);
    }

    pub fn get_hash(&self) -> &Block512 {
        return &self.hash;
    }

    pub fn user_path(&self) -> PathBuf {
        get_base_path().join(&self.hash.as_hex())
    }
}

impl Display for UserInfo {

    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Name: {}\nHash: {}", &self.username, &self.hash)
    }
}
