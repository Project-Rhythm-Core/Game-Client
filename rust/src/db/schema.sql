BEGIN;

CREATE TABLE IF NOT EXISTS beatmapsets (
    id INTEGER PRIMARY KEY,
    format TEXT NOT NULL,
    folder_path TEXT UNIQUE NOT NULL,
    title TEXT,
    artist TEXT,
    creator TEXT,
    last_modified INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS beatmaps (
    id INTEGER PRIMARY KEY,
    set_id INTEGER NOT NULL REFERENCES beatmapsets(id),
    file_path TEXT UNIQUE NOT NULL,
    last_modified INTEGER NOT NULL,
    title TEXT NOT NULL,
    artist TEXT NOT NULL,
    version TEXT,
    key_count INTEGER NOT NULL,
    difficulty_value REAL,
    hp_drain_rate REAL,
    overall_difficulty REAL,
    note_count INTEGER,
    ln_count INTEGER
);

CREATE TABLE IF NOT EXISTS song_folders (
    id INTEGER PRIMARY KEY,
    folder_path TEXT UNIQUE,
    last_modified INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_beatmaps_set_id ON beatmaps(set_id);
CREATE INDEX IF NOT EXISTS idx_beatmapsets_folder_path ON beatmapsets(folder_path);

COMMIT;