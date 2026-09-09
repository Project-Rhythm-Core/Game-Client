use std::{fs::DirEntry, hash::Hasher, path::Path, time::{SystemTime, UNIX_EPOCH}};

use twox_hash::XxHash3_64;

pub fn hash_folder_names(folder_path: &Path) -> String {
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

fn to_unix_timestamp(time: SystemTime) -> i64 {
    match time.duration_since(UNIX_EPOCH) {
        Ok(duration) => duration.as_secs() as i64,
        Err(_) => 0,
    }
}