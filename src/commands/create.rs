use crate::operations::create;

pub fn create_cmd(filename: Option<String>, text: Option<String>) {
    match (filename, text) {
        (Some(file_name), Some(text)) => match create::create_op(&file_name, &text) {
            Ok(()) => println!("file '{file_name}' created"),
            Err(e) => eprintln!("Couldn't create file {file_name} due to reason :- {e}"),
        },
        _other => println!(
            "-c needs a filename and content, you can use double quotes to keep the file empty."
        ),
    }
}
