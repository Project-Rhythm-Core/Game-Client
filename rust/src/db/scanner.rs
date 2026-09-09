use std::path::PathBuf;

use godot::global::godot_print;
use rusqlite::Connection;

const EXPECTED_SONGS_FOLDERS: [&str; 3] = ["Osu", "BMS", "O2jam"];

// LEVEL 1: check Songs folders for quick changes
pub fn level_1_check(conn: &Connection, path: &PathBuf) {

    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {

            let name = entry.file_name().to_string_lossy().to_string();
            let is_valid = entry.path().is_dir() && EXPECTED_SONGS_FOLDERS.contains(&name.as_str());

            if !is_valid { continue; }

            godot_print!("Checking folder: {}...", name);

            let folder_path = entry.path();
            let folder_str = folder_path.to_string_lossy().to_string();
            let folder_hash = super::utilities::hash_folder_names(&folder_path);

            let needs_update = match super::cache::get_song_folder_cache(conn, &folder_str) {
                None => {
                    godot_print!("New folder, require scan");
                    true
                }
                Some(old_hash) if old_hash != folder_hash => {
                    godot_print!("Changes detected (hash), next level check required...");
                    true
                }
                Some(_) => {
                    godot_print!("No changes detected, no update required");
                    false
                }
            };   

            if needs_update { super::cache::update_folder_cache(conn, &folder_str, folder_hash); }  

            level_2_check(conn, folder_path);
        }
    }
}

pub fn level_2_check(conn: &Connection, path: PathBuf) {
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {

            let name = entry.file_name().to_string_lossy().to_string();
            let is_valid = entry.path().is_dir();

            if !is_valid { continue; }

            godot_print!("Checking folder {}", name);
        }
    }
}