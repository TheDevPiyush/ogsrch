use crate::operations::search;

pub fn search_cmd(path: Option<String>, target_file: Option<String>, search_all: Option<String>) {
    match (path, target_file, search_all) {
        (Some(path), Some(target_file), search_all) => {
            let found = search::search_op(&path, &target_file, search_all.as_deref());

            if found.is_empty() {
                eprintln!("Couldn't find any files. Maybe check spelling?");
            }

            for output in found.iter() {
                println!("{}", output);
            }
        }
        _other => {
            println!("-s needs path to search & a file_name")
        }
    }
}
