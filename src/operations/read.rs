use std::{fs, io};

pub fn read_op(file_name: &str) -> Result<String, io::Error> {
    fs::read_to_string(file_name)
}
