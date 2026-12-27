use crate::operations::create;

pub fn create_cmd(filename: Option<String>, text: Option<String>) {
    match (filename, text) {
        (Some(file_name), Some(text)) => match create::create_op(&file_name, &text) {
            _ => {
                println!("{text}");
            }
        },
        _other => println!("-c needs a filename and content"),
    }
}
