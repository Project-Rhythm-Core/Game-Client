use std::{path::PathBuf};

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
            let mtime = match std::fs::metadata(&folder_path).and_then(|m| m.modified()) {
                Ok(modified) => super::utilities::to_unix_timestamp(modified),
                Err(_) => {
                    continue;
                }
            };

            let needs_update = match super::cache::get_song_folder_cache_last_modified(conn, &folder_str) {
                None => {
                    godot_print!("New folder");
                    true
                }
                Some(old_time) if old_time != mtime => {
                    godot_print!("Changes detected (mtime)");
                    true
                }
                Some(_) => {
                    godot_print!("No changes detected, no update required");
                    false
                }
            };   

            if needs_update { super::cache::update_song_folder_cache(conn, &folder_str, mtime); }  

            level_2_check(conn, folder_path, name);
        }
    }
}

// LEVEL 2: check set folders for quick changes
pub fn level_2_check(conn: &Connection, path: PathBuf, format: String) {
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            
            let name = entry.file_name().to_string_lossy().to_string();
            let is_valid = entry.path().is_dir();
            
            if !is_valid { continue; }
            
            godot_print!("Checking folder {}", name);

            let folder_path = entry.path();
            let folder_str = folder_path.to_string_lossy().to_string();
            let mtime = match std::fs::metadata(&folder_path).and_then(|m| m.modified()) {
                Ok(modified) => super::utilities::to_unix_timestamp(modified),
                Err(_) => {
                    continue;
                }
            };

            let needs_update = match super::cache::get_beatmapsets_cache_last_modified(conn, &folder_str) {
                None => {
                    godot_print!("New folder, require scan");
                    true
                }
                Some(old_time) if old_time != mtime => {
                    godot_print!("Changes detected (mtime), next level check required...");
                    true
                }
                Some(_) => {
                    godot_print!("No changes detected, no update required");
                    false
                }
            };

            if needs_update { 
                super::cache::update_beatmapsets_cache(conn, &folder_str, mtime, &format);
            }  

        }
    }
}

pub fn cleanup_orphans(conn: &Connection) {
    if let Ok(paths) = super::cache::get_beatmapsets_paths(conn) {
        godot_print!("Paths found:");
        for path in paths {

            match std::fs::exists(&path) {
                Ok(found) => {
                    if found { continue; }
                    godot_print!("{path} dont exist, removing...");
                    super::cache::remove_beatmapset(conn, path);
                }
                Err(_) => {
                    godot_print!("Error looking for path, {path}");
                }
            }
        }
    }
}