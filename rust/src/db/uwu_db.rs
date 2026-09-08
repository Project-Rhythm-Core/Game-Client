use std::path::{Path, PathBuf};

use godot::prelude::*;
use rusqlite::{Connection};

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

        level_1_check(&songs_path);

        true
    } 
}

// LEVEL 1: check Songs folders for quick changes
fn level_1_check(path: &PathBuf) {

    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {

            let name = entry.file_name().to_string_lossy().to_string();
            
            if entry.path().is_dir() && EXPECTED_SONGS_FOLDERS.contains(&name.as_str()) {
                godot_print!("Checking folder: {}", name);
            }
        }
    }
}

