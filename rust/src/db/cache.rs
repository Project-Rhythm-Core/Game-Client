use godot::global::godot_print;
use rusqlite::Connection;

pub fn update_song_folder_cache(conn: &Connection, folder_str: &str, last_modified: i64) {
    let result = conn.execute(
        "INSERT INTO song_folders (folder_path, last_modified)
            VALUES (?1, ?2)
            ON CONFLICT(folder_path) DO UPDATE SET last_modified = ?2",
        rusqlite::params![folder_str, last_modified]
    );

    if let Err(e) = result {
        godot_print!("Error updating song_folders: {:?}", e);
    }
}

pub fn get_song_folder_cache_last_modified(conn: &Connection, folder: &str) -> Option<i64> {
    conn.query_row("SELECT last_modified FROM song_folders WHERE folder_path = ?1",
        [folder],
        |row| row.get(0)
    )
    .ok()
}

pub fn get_beatmapsets_cache_last_modified(conn: &Connection, folder_str: &str) -> Option<i64> {
    conn.query_row("SELECT last_modified FROM beatmapsets WHERE folder_path = ?1",
        [folder_str],
        |row| row.get(0)
    )
    .ok()
}

pub fn update_beatmapsets_cache(conn: &Connection, folder_str: &str, last_modified: i64, format: &str) {
    let result = conn.execute(
        "INSERT INTO beatmapsets (folder_path, last_modified, format)
            VALUES (?1, ?2, ?3)
            ON CONFLICT(folder_path) DO UPDATE SET last_modified = ?2",
        rusqlite::params![folder_str, last_modified, format]
    );

    if let Err(e) = result {
        godot_print!("Error updating beatmapsets: {:?}", e);
    }
}

pub fn get_beatmapsets_paths(conn: &Connection) -> Result<Vec<String>, rusqlite::Error> {
    let mut stmt = conn.prepare("SELECT folder_path FROM beatmapsets")?;
    let mut rows = stmt.query([])?;

    let mut paths = Vec::new();

    while let Some(row) = rows.next()? {
        paths.push(row.get(0)?);
    }

    Ok(paths)
}

pub fn remove_beatmapset(conn: &Connection, folder_path: String) {
    let result = conn.execute(
        "DELETE FROM beatmapsets WHERE folder_path = ?1",
        [&folder_path]
    );

    if let Err(e) = result {
        godot_print!("Error deleting beatmapset: {:?}", e);
    }

    godot_print!("Removed beatmapset {folder_path}");
}

pub fn get_beatmap_last_modified(conn: &Connection, file_path: &str) -> Option<i64> {
    conn.query_row(
        "SELECT last_modified FROM beatmaps WHERE file_path = ?1",
        [file_path],
        |row| row.get(0)
    )
    .ok()
}

pub fn update_beatmap_cache(conn: &Connection, file_path: &str, last_modified: i64) {
    let result = conn.execute(
        "INSERT INTO beatmaps (file_path, last_modified)
            VALUES (?1, ?2)
            ON CONFLICT(folder_path) DO UPDATE set last_modified = ?2",
        rusqlite::params![file_path, last_modified]
    );

    if let Err(e) = result {
        godot_print!("Error updating beatmap: {:?}", e);
    }
}