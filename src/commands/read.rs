use crate::operations::read;

pub fn read_cmd(file_path: Option<String>) {
    match file_path {
        Some(file_path) => match read::read_op(&file_path) {
            Ok(content) => {
                println!("{content}");
                return;
            }
            Err(e) => {
                println!("Couldn't read file {file_path} due to reason :- {e}");
                return;
            }
        },
        None => println!("-r needs a filename"),
    }
}
