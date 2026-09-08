use std::{fs::DirEntry, hash::Hasher, path::{Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};

use godot::prelude::*;
use rusqlite::{Connection};
use twox_hash::XxHash3_64;

const INIT_SQL: &str = include_str!("schema.sql");
const EXPECTED_SONGS_FOLDERS: [&str; 3] = ["Osu", "BMS", "O2jam"];

#[derive(GodotClass)]
#[class(base=Node)]
struct UwuDb {
    conn: Option<Connection>,
    base: Base<Node>
}

#[godot_api]
impl INode for UwuDb {
    fn init(base: Base<Node>) -> Self {
        Self { conn: None, base }
    }
}

#[godot_api]
impl UwuDb {
    #[func]
    fn init_db(&mut self, path: GString) -> bool {
        match Connection::open(path.to_string()) {
            Ok(conn) => {
                if let Err(e) = conn.execute_batch(INIT_SQL) {
                    godot_print!("Error creating tables: {:?}", e);
                    return false;
                }
                self.conn = Some(conn);
                true
            }
            Err(e) => {
                godot_print!("Error opening DB: {:?}", e);
                false
            }
        }
    }
    #[func]
    fn check_integrity(&self, path: GString) -> bool {

        let songs_path = Path::new(&path.to_string()).join("Songs");
        let conn = match &self.conn {
            Some(c) => c,
            None => {
                godot_print!("no open connection");
                return false;
            }
        };

        level_1_check(conn ,&songs_path);

        true
    } 
}

// LEVEL 1: check Songs folders for quick changes
fn level_1_check(conn: &Connection,path: &PathBuf) {

    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {

            let name = entry.file_name().to_string_lossy().to_string();
            let is_valid = entry.path().is_dir() && EXPECTED_SONGS_FOLDERS.contains(&name.as_str());

            if !is_valid { continue; }

            godot_print!("Checking folder: {}...", name);
            let folder_path = entry.path();
            
            // Get last modified from path metadata
            let mtime = match std::fs::metadata(&folder_path) {
                Ok(m) => match m.modified() {
                    Ok(t) => to_unix_timestamp(t),
                    Err(_) => continue,
                },
                Err(_) => continue,
            };

            let folder_str = folder_path.to_string_lossy().to_string();

            // Get last modified from DB
            let stored_mtime: Option<i64> = conn
                .query_row(
                    "SELECT last_modified FROM song_folders WHERE folder = ?1",
                    [&folder_str],
                    |row| row.get::<_, i64>(0),
                )
                .ok();

            // First quick match of last_modified, it cant be fully trusted so in case it match
            // Hash comparation has to be done too
            match stored_mtime {
                None => {
                    godot_print!("New Folder, required scan");
                    let folder_hash = hash_folder_names(&folder_path);
                    godot_print!("hash {:?}", folder_hash);
                    update_folder_cache(conn, &folder_str, &folder_hash, mtime);
                }
                Some(old_mtime) if old_mtime != mtime => {
                    godot_print!("changes detected, next level check required...");
                    let folder_hash = hash_folder_names(&folder_path);
                    update_folder_cache(conn, &folder_str, &folder_hash, mtime);

                }
                Some(_) => {
                    godot_print!("mtime match, hash required for 100% integrity trust");
                    let folder_hash = hash_folder_names(&folder_path);
                    godot_print!("hash {:?}", folder_hash);
                }
            }
                

        }
    }
}

// Convert SystemTime to i64 to compare against DB
fn to_unix_timestamp(time: SystemTime) -> i64 {
    match time.duration_since(UNIX_EPOCH) {
        Ok(duration) => duration.as_secs() as i64,
        Err(_) => 0,
    }
}

fn hash_folder_names(folder_path: &Path) -> String {
    let mut hasher = XxHash3_64::with_seed(0);

    if let Ok(entries) = std::fs::read_dir(folder_path) {
        let mut names: Vec<String> = entries
            .flatten()
            .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false) && !is_hidden(e))
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();

        names.sort();

        for name in names {
            hasher.write(name.as_bytes());
        }
    }

    format!("{:x}", hasher.finish())
}

fn is_hidden(entry: &DirEntry) -> bool {
    entry.file_name()
        .to_str()
        .map(|s| s.starts_with("."))
        .unwrap_or(false)
}

fn update_folder_cache(conn: &Connection, folder: &str, hash: &str, mtime: i64) {
    let result = conn.execute(
        "INSERT INTO song_folders (folder, hash, last_modified)
            VALUES (?1, ?2, ?3)
            ON CONFLICT(folder) DO UPDATE SET hash = ?2, last_modified = ?3",
        rusqlite::params![folder, hash, mtime]
    );

    if let Err(e) = result {
        godot_print!("Error updating song_folders: {:?}", e);
    }
}

