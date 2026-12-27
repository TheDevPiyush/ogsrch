use std::{fs, io};

pub fn delete_op(file_name: &str) -> Result<(), io::Error> {
    fs::remove_file(file_name)
}