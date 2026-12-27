// pwm2.3

use chrono::{DateTime, NaiveDateTime};
use pwm2_rust::{
    block::Block512, bytes::Bytes, connect, entry::Entry, entry_file::EntryFile, smsg::SMsg, user_info::UserInfo, *,
};
use std::{fs, path::Path};
use rand::Rng;
use arboard::Clipboard;

fn main() {
    println!("PWM 2.3");
    if fs::metadata(&get_base_path()).is_err() {
        println!("Creating files in {:?}\nClose program if you don't want to.",
            std::env::current_dir().expect("Couldn't get current directory"));
        get_input("Press enter to accept ");
    }
    create_dir(&get_base_path());

    let mut user_info = UserInfo::new();
    let mut clipboard = Clipboard::new().expect("Error getting clipboard");

    println!("type 'help' for list of commands");
    loop {
        let input = get_input("> ").to_lowercase();
        let args: Vec<&str> = input.as_str().split(' ').collect();
        match args[..] {
            ["new", name] => {
                if let Some(entry) = new_entry(&user_info) {
                    if let Some(mut entry_file) = get_file(&user_info, name) {
                        entry_file.add(entry);
                        show_save(save_file(&user_info, &entry_file));
                    } else {
                        let entry_file = EntryFile::new(&user_info, name, entry);
                        show_save(save_file(&user_info, &entry_file));
                    }
                }
            },
            ["new", name, length] if length.parse::<usize>().is_ok() => {
                let length = length.parse::<usize>().unwrap();
                if let Some(entry) = random_entry(&user_info, length) {
                    if let Some(mut entry_file) = get_file(&user_info, name) {
                        entry_file.add(entry);
                        show_save(save_file(&user_info, &entry_file));
                    } else {
                        let entry_file = EntryFile::new(&user_info, name, entry);
                        show_save(save_file(&user_info, &entry_file));
                    }
                }
            },
            ["open", name] => open(&user_info, name, 0),
            ["open", name, backup] if backup.parse::<usize>().is_ok() => {
                let backup = backup.parse::<usize>().unwrap();
                open(&user_info, name, backup);
            },
            ["copy", name] => copy(&user_info, name, 0, &mut clipboard),
            ["copy", name, backup] if backup.parse::<usize>().is_ok() => {
                let backup = backup.parse::<usize>().unwrap();
                copy(&user_info, name, backup, &mut clipboard);
            },
            ["update", name] => {
                if let Some(mut entry_file) = get_file(&user_info, name) {
                    update(&user_info, &mut entry_file)
                }
            },
            ["revert", name] => revert(&user_info, name, 1),
            ["revert", name, backup] if backup.parse::<usize>().is_ok() => {
                let backup = backup.parse::<usize>().unwrap();
                revert(&user_info, name, backup);
            },
            ["list"] => {
                for file_name in get_file_names(&user_info) {
                    println!("{}", file_name);
                }
            },
            ["list", search] => {
                for file_name in get_file_names(&user_info) {
                    if file_name.to_lowercase().contains(&search.to_lowercase()) {
                        println!("{}", file_name);
                    }
                }
            }
            ["date", name] => {
                if let Some(entry_file) = get_file(&user_info, name) {
                    if let Some(latest) = entry_file.get(0) {
                        println!("{}", latest.get_timestamp());
                    }
                }
            },
            ["backups", name] => {
                if let Some(entry_file) = get_file(&user_info, name) {
                    let dates = entry_file.dates();
                    for i in 0..dates.len() {
                        println!("{}: {}", i, dates[i].get_timestamp());
                    }
                }
            },
            ["rename", name, new] => {
                if let Some(mut entry_file) = get_file(&user_info, name) {
                    if get_file(&user_info, new).is_some() {
                        print!("Cannot rename to '{}', ", new);
                        println!("a file with that name already exists");
                        continue;
                    }
                    entry_file.rename(&user_info, new);
                    show_save(save_file(&user_info, &entry_file));
                } else {
                    println!("'{}' doesn't exist", &name);
                }
            },
            ["remove", name] => {
                if let Some(entry_file) = get_file(&user_info, name) {
                    if get_input(&format!(
                        "Type 'remove {}' again to permanently delete this file\n",
                        name)) == format!("remove {}", name) {
                        if let Err(e) = 
                            fs::remove_file(entry_file.get_path(&user_info)) {
                                eprintln!("{}", e);
                        } else {
                            println!("Removed '{name}'");
                        }
                    }
                } else {
                    println!("'{}' does not exist", name);
                }
            },
            ["sync"] => {
                if let Err(e) = connect::host_connection(&user_info) {
                    println!("{}", e);
                }
            },
            ["sync", ip] => {
                if let Err(e) = connect::client_connection(&user_info, ip) {
                    println!("{}", e);
                }
            },
            ["help"] => {
                println!();
                println!("Available Commands:");
                println!("new <name>               - Creates a new file with the given name");
                println!("new <name> <length>      - Creates a new file with the given name and a random password of given length");
                println!("open <name>              - Opens the specified file");
                println!("open <name> <backup>     - Opens the specified file, with specified entry backup");
                println!("copy <name>              - Copys the specified file");
                println!("copy <name> <backup>     - Copys the specified file, with specified entry backup");
                println!("update <name>            - Displays the latest entry then prompts for a new one");
                println!("revert <name>            - Reverts the file to the previous entry");
                println!("revert <name> <backup>   - Reverts the file to the specified backup entry");
                println!("list                     - Lists available files");
                println!("list <name>              - Lists files matching or containing the specified name");
                println!("date <name>              - Shows the date of the last entry in the file");
                println!("backups <name>           - Lists the dates of all the backups in the file");
                println!("rename <name> <new_name> - Copies the first file into the second file");
                println!("remove <name>            - Permanently deletes the specified file");
                println!("sync                     - Hosts a synchronisation");
                println!("sync <ip>                - Connects to the given ip to sync files");
                println!("help                     - This is it");
                println!("logout                   - Lets you change user");
                println!("user                     - Displays current user");
                println!("clear                    - Clears the terminal");
                println!("exit                     - Exits the program");
                println!();
            },
            ["logout"] => user_info = UserInfo::new(),
            ["user"] => println!("{}", user_info),
            ["clear"] => {
                clearscreen::clear().expect("Failed to clear screen");
            },
            ["exit", ..] => break,
            [""] | [] => continue,
            ["import"] => {
                for file in fs::read_dir("./plain")
                    .expect("Unable to read user directory") {
                    // If there is a file
                    if let Ok(file) = file {
                        // If the file has a name
                        if let Some(name) = file.file_name().to_str() {
                            let data = load(Path::new(&format!("./plain/{}", name))).unwrap();
                            let data = String::from_bytes(&data);
                            let mut lines = data.lines();
                            println!("{}", name);
                            let mut entry_file = EntryFile::new_empty(&user_info, name.trim_end_matches(".txt"));
                            let fmt = "%Y-%m-%d %H:%M:%S.%f UTC";
                            while let Some(time) = lines.next() {
                                let timestamp = NaiveDateTime::parse_from_str(time, fmt).unwrap().and_utc();
                                let msg = lines.next().unwrap();
                                let mut msg = SMsg::new(&String::from(msg));
                                msg.encrypt(&user_info).unwrap();
                                let entry = Entry::new_manual(msg, timestamp);
                                entry_file.add(entry);
                            }
                            println!("{}", entry_file);
                            save_file(&user_info, &entry_file).unwrap();
                        }
                    }
                }
            },
            _ => println!("Invalid input. Type 'help' for list of commands"),
        }
    }
}

fn new_entry(user_info: &UserInfo) -> Option<Entry> {
    let mut message = SMsg::new::<String>(&get_input("Enter message: "));
    if let Err(e) = message.encrypt(user_info) {
        println!("Error encrypting file: {:?}", e);
        return None;
    }
    return Some(Entry::new(message));
}

fn random_entry(user_info: &UserInfo, length: usize) -> Option<Entry> {
    let mut string = memorable_string(length);
    println!("{}", string);
    let mut input = get_input("generate a new password? (y/n) ").to_lowercase();
    while input == "y" {
        string = memorable_string(length);
        println!("{}", string);
        input = get_input("generate a new password? (y/n) ").to_lowercase();
    }
    let mut message = SMsg::new::<String>(&string);
    if let Err(e) = message.encrypt(user_info) {
        println!("Error encrypting file: {:?}", e);
        return None;
    }
    return Some(Entry::new(message));
}

/// Creates a random string by generating small(4-7) random alphanumeric substrings
/// and joins them with a seperator character until the desired length is met
fn memorable_string(length: usize) -> String {
    let mut string = String::new();
    let mut seperator = random_special_char();
    while string.len() < length {
        // Add short string
        let length = rand::thread_rng().gen_range(4..=7);
        let segment: String = rand::thread_rng()
            .sample_iter(&rand::distributions::Alphanumeric)
            .take(length)
            .map(char::from)
            .collect();
        string += &segment;

        // Add seperator
        string += &String::from(seperator);
        // Change to change seperator
        let x = rand::thread_rng().gen_range(0..=1);
        if x == 0 {
            seperator = random_special_char();
        }
    }
    return string[..length].to_string();
}

fn random_special_char() -> char {
    // brute force because I can't think of a better way right now
    loop {
        let value = rand::thread_rng()
            .gen_range::<u8, _>(33..=126);
        if (33..=47).contains(&value) {
            return value as char;
        } else if (58..=64).contains(&value) {
            return value as char;
        } else if (91..=96).contains(&value) {
            return value as char;
        } else if (123..=126).contains(&value) {
            return value as char;
        }
    }
}

fn open(user_info: &UserInfo, name: &str, index: usize) {
    if let Some(entry_file) = get_file(&user_info, name) {
        if let Some(entry) = open_entry(&user_info, &entry_file, index) {
            println!("\n{}\n", entry);
        } else {
            println!("\nCould not open specified entry\n");
        }
    } else {
        println!("\nCould not find file: {}\n", name);
    }
}

/// Returns the decrypted message of the [Entry] specified by index
fn open_entry(user_info: &UserInfo, entry_file: &EntryFile, index: usize) ->
    Option<String> {
    if let Some(entry) = entry_file.get(index) {
        let mut message = entry.get_message();
        if let Err(e) = message.decrypt(user_info) {
            println!("Error decrypting file: {:?}", e);
            return None;
        }
        return Some(message.to_utf8_string());
    }
    return None;
}

fn copy(user_info: &UserInfo, name: &str, index: usize, clipboard: &mut Clipboard) {
    if let Some(entry_file) = get_file(&user_info, name) {
        if let Some(entry) = open_entry(&user_info, &entry_file, index) {
            if let Ok(_) = clipboard.set_text(&entry) {
                println!("\nEntry Copyied\n");
            } else {
                if confirm_message("Failed to copy entry. Display instead?") {
                    println!("\n{}\n", entry);
                }
            }
        } else {
            println!("\nCould not open specified entry\n");
        }
    } else {
        println!("\nCould not find file: {}\n", name);
    }
}

fn update(user_info: &UserInfo, entry_file: &mut EntryFile) {
    if let Some(latest) = open_entry(&user_info, &entry_file, 0) {
        println!("{}", &latest);
        if let Some(entry) = new_entry(&user_info) {
            entry_file.add(entry);
            show_save(save_file(&user_info, &entry_file));
        }
    } else {
        println!("Couldn't open entry");
    }
}

fn revert(user_info: &UserInfo, name: &str, index: usize) {
    if let Some(mut entry_file) = get_file(&user_info, name) {
        if entry_file.len() <= 1 {
            eprintln!("Cannot revert, there is nothing to revert to.");
            return ();
        }
        if index >= entry_file.len() {
            eprintln!("Index '{}' too large", index);
            return ();
        }
        println!("Latest Entry:\n{}", open_entry(&user_info, &entry_file, 0).unwrap());
        println!("Reverting to:\n{}", open_entry(&user_info, &entry_file, index).unwrap());
        let input = get_input("Are you sure (y/n) ").to_lowercase();
        match input.as_str() {
            "y" => {
                for _ in 0..index {
                    if let Err(e) = entry_file.remove(0) {
                        eprintln!("{}", e);
                        return ();
                    }
                }
                show_save(save_file(&user_info, &entry_file));
            },
            _ => (),
        }
    }
}

fn get_file_names(user_info: &UserInfo) -> Vec<String> {
    let mut file_names = vec![];
    for file in fs::read_dir(user_info.user_path())
        .expect("Unable to read user directory") {
        // If there is a file
        if let Ok(file) = file {
            // If the file has a name
            if let Some(name) = file.file_name().to_str() {
                // Need to decrypt name using user_info.get_hash()
                let name = &Block512::from_hex(name) ^ user_info.get_hash();
                file_names.push(name.to_utf8_string());
            }
        }
    }
    return file_names;
}

fn show_save(result: std::io::Result<()>) {
    if let Err(e) = result {
        eprintln!("{}", e);
    } else {
        println!("File saved successfully");
    }
}
