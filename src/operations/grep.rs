use std::fs;
use walkdir::WalkDir;

use super::search::is_ignored;

const MAX_FILE_SIZE_TO_LOAD: u64 = 5 * 1024 * 1024;

pub fn grep_op(path: &str, text: &str, search_all: Option<&str>) -> Vec<String> {
    let search_all_flag = search_all == Some("--all");
    let text = text.to_lowercase();
    let mut found = Vec::new();

    let walker = WalkDir::new(path)
        .into_iter()
        .filter_entry(|e| search_all_flag || !is_ignored(e));

    for entry in walker.filter_map(|e| e.ok()) {
        if !entry.file_type().is_file() {
            continue;
        }

        let Ok(info) = entry.metadata() else {
            continue;
        };

        if info.len() > MAX_FILE_SIZE_TO_LOAD {
            continue;
        }

        let Ok(content) = fs::read_to_string(entry.path()) else {
            continue;
        };

        for (i, line) in content.lines().enumerate() {
            if line.to_lowercase().contains(&text) {
                found.push(format!(
                    "{}:{}: {}",
                    entry.path().display(),
                    i + 1,
                    line.trim()
                ));
            }
        }
    }

    found
}
