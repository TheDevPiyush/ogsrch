use std::{fs, io};

pub fn create(file_name: &str, content: &str) -> Result<(), io::Error> {
    fs::write(file_name, content)
}
