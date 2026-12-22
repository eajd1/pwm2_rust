use crate::{
    block::Block512, bytes::Bytes, entry_file::EntryFile, user_info::UserInfo,
};
use std::{
    fs, io::{Write, stdin, stdout}, path::{Path, PathBuf},
};
use rpassword::read_password;

pub mod block;
pub mod smsg;
pub mod user_info;
pub mod entry;
pub mod entry_file;
pub mod bytes;
pub mod connect;



pub fn save(path: &Path, data: &Vec<u8>) -> std::io::Result<()> {
    fs::write(path, data)
}

pub fn load(path: &Path) -> Result<Vec<u8>, std::io::Error> {
    fs::read(path)
}

pub fn confirm_message(message: &str) -> bool {
    loop {
        let answer = get_input(&(message.to_owned() + " [Y/n]")).to_lowercase();
        match answer.as_str() {
            "y" | "" => return true,
            "n" => return false,
            _ => continue,
        }
    }
}

/// Creates a new directory, except when the directory already exists,
/// printing all errors to stderr
pub fn create_dir(path: &PathBuf) {
    if let Err(err) = fs::create_dir(path) {
        if err.kind() != std::io::ErrorKind::AlreadyExists {
            eprintln!("{}", err);
        }
    }
}

/// Returns the current_dir/files
pub fn get_base_path() -> PathBuf {
    return std::env::current_dir().unwrap().join("files");
}

/// Shows message in the console and reads a line input
pub fn get_input(message: &str) -> String {
    // User input
    print!("{}", message);
    stdout().flush().unwrap();
    let mut input = String::new();
    stdin().read_line(&mut input).unwrap();
    return input.trim_end().to_string();
}

/// Shows message in the console and reads a line input without showing it
pub fn get_password(message: &str) -> String {
    loop {
        print!("{}", message);
        stdout().flush().unwrap();
        match read_password() {
            Ok(password) => return password,
            Err(e) => {
                println!("Couldn't read password ({})", e);
                continue;
            },
        }
    }
}

/// Gets a password from the user twice to ensure they typed it correctly
pub fn get_confirm_password() -> String {
    loop {
        let password = get_password("Enter password: ");
        let confirm = get_password("Confirm password: ");
        if password == confirm {
            return password;
        }
        else {
            println!("Passwords not equal! Try again");
        }
    }
}

/// Returns the [EntryFile] of the given name, if it exists
pub fn get_file(user_info: &UserInfo, name: &str) -> Option<EntryFile> {
    let name = Block512::from_bytes(name.as_bytes());
    let name = &name ^ &user_info.get_hash();
    match load(&user_info.user_path().join(&name.as_hex())) {
        Ok(file) => Some(rmp_serde::from_slice(&file).unwrap()),
        Err(_) => {
            None
        },
    }
}

/// Saves the given [EntryFile] to the disk
pub fn save_file(user_info: &UserInfo, entry_file: &EntryFile) -> std::io::Result<()> {
    save(&entry_file.get_path(&user_info), &rmp_serde::to_vec(&entry_file).unwrap())
}
