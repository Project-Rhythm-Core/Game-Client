use std::{path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

use godot::global::godot_print;
use rusqlite::Connection;

const EXPECTED_SONGS_FOLDERS: [&str; 3] = ["Osu", "BMS", "O2jam"];

// LEVEL 1: check Songs folders for quick changes
pub fn level_1_check(conn: &Connection,path: &PathBuf) {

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

            let folder_hash = super::utilities::hash_folder_names(&folder_path);

            // First quick match of last_modified, it cant be fully trusted so in case it match
            // Hash comparation has to be done too
            let needs_scan = match stored_mtime {
                None => {
                    godot_print!("New folder, require scan");
                    true
                }
                Some(old_mtime) if old_mtime != mtime => {
                    godot_print!("Changes detected (mtime), next level check required...");
                    true
                }
                Some(_) => {
                    let stored_hash: Option<String> = conn
                        .query_row("SELECT hash FROM song_folders WHERE folder = ?1",
                        [&folder_str],
                        |row| row.get(0)
                        )
                        .ok();

                    if stored_hash.as_deref() != Some(folder_hash.as_str()) {
                        godot_print!("Changes detected (hash), next level check required...");
                        true
                    } else {
                        godot_print!("No changes detected");
                        false
                    }
                }
            };   

            if needs_scan {
                super::cache::update_folder_cache(conn, &folder_str, &folder_hash, mtime);
                level_2_check(conn, &folder_path);
            }

        }
    }
}

pub fn level_2_check(conn: &Connection, path: &PathBuf) {
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {

            let name = entry.file_name().to_string_lossy().to_string();
            let is_valid = entry.path().is_dir();

            if !is_valid { continue; }

            godot_print!("Checking folder {}", name);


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