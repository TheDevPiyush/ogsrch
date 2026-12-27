use crate::operations::search;

pub fn search_cmd(path: Option<String>, target_file: Option<String>, search_all: Option<String>) {
    match (path, target_file, search_all) {
        (Some(path), Some(target_file), search_all) => {
            match search::search_op(&path, &target_file, search_all.as_deref()) {
                Some(found) => {
                    println!("{found}");
                }
                None => {
                    println!("couldn't find file. maybe try changing spelling?")
                }
            }
        }
        _other => {
            println!("-s needs path to search & a file_name")
        }
    }
}
