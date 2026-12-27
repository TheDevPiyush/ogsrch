use crate::operations::delete;

pub fn delete_cmd(file_path: Option<String>) {
    match file_path {
        Some(file_path) => match delete::delete_op(&file_path) {
            Ok(_) => {
                println!("{file_path} is deleted successfully");
                return;
            }
            Err(e) => {
                println!("Couldn't delete file {file_path} due to reason :- {e}");
                return;
            }
        },
        None => println!("-d needs a filename"),
    }
}
