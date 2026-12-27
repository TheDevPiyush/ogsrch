use crate::operations::create;
use crate::operations::delete;
use crate::operations::read;
use crate::operations::search;

use std::env;

pub fn main() {
    let mut args = env::args().skip(1);

    while let Some(arg) = args.next() {
        //
        match arg.as_str() {
            //
            // this readsss a filee
            "-r" => match args.next() {
                Some(file_name) => match read::read(&file_name) {
                    Ok(content) => {
                        println!("{content}");
                        return;
                    }
                    Err(e) => {
                        println!("Couldn't read file {file_name} due to reason :- {e}");
                        return;
                    }
                },
                None => println!("-r needs a filename"),
            },

            // this creates/overwrites a fileee
            "-c" => match (args.next(), args.next()) {
                (Some(file_name), Some(text)) => match create::create(&file_name, &text) {
                    _ => {
                        println!("{text}");
                        return;
                    }
                },
                _other => println!("-c needs a filename and content"),
            },

            // this deletes the file
            "-d" => match args.next() {
                Some(file_name) => match delete::delete(&file_name) {
                    Ok(_) => {
                        println!("{file_name} is deleted successfully");
                        return;
                    }
                    Err(e) => {
                        println!("Couldn't delete file {file_name} due to reason :- {e}");
                        return;
                    }
                },
                None => println!("-d needs a filename"),
            },

            "-s" => match (args.next(), args.next(), args.next()) {
                (Some(path), Some(target_file), search_all) => {
                    match search::search(&path, &target_file, search_all.as_deref()) {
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
            },

            // this is an easter-egg.. hehe
            "piyush" => {
                println!("Merry Christmas. This project has started today on 25 Dec 2026.");
                return;
            }

            "quit" => {
                println!("we trigger a quite function!!");
                return;
            }

            other => {
                println!("WRONG COMMAND : {other}");
                return;
            }
        }
    }
}
