use walkdir::{DirEntry, WalkDir};

const IGNORED: &[&str] = &[
    "node_modules",
    "target",
    "dist",
    "build",
    "__pycache__",
    "venv",
];

fn is_ignored(entry: &DirEntry) -> bool {
    if entry.depth() == 0 || !entry.file_type().is_dir() {
        return false;
    }

    match entry.file_name().to_str() {
        Some(name) => name.starts_with(".") || IGNORED.contains(&name),
        None => false,
    }
}

pub fn search_op(path: &str, target_file: &str, search_all: Option<&str>) -> Option<String> {
    let mut search_all_flag = false;

    if search_all == Some("--all") {
        search_all_flag = true
    }

    let walker = WalkDir::new(path)
        .into_iter()
        .filter_entry(|e| search_all_flag || !is_ignored(e));

    for entry in walker.filter_map(|e| e.ok()) {
        // println!("{}", entry.path().display()); -- this prints folder names in loop, looks really cool

        if let Some(name) = entry.file_name().to_str() {
            if name.contains(target_file) {
                return Some(entry.path().display().to_string());
            }
        }
    }
    None
}
