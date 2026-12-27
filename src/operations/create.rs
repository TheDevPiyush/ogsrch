use std::{
    fs::File,
    io::{self, Write},
};

pub fn create_op(file_name: &str, text: &str) -> Result<(), io::Error> {
    let mut file = File::create_new(file_name)?;
    file.write_all(text.as_bytes())
}
