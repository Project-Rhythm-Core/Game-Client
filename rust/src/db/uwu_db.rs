use std::path::Path;

use godot::prelude::*;
use rusqlite::{Connection};
use super::scanner;

const INIT_SQL: &str = include_str!("schema.sql");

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

        scanner::level_1_check(conn ,&songs_path);
        scanner::cleanup_orphans(conn);
        true
    } 
}