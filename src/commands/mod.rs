use std::env;

mod create;
mod delete;
mod read;
mod search;

pub fn main() {
    let mut args = env::args().skip(1);

    while let Some(arg) = args.next() {
        //
        match arg.as_str() {
            //
            // this readsss a filee
            "-r" => read::read_cmd(args.next()),

            //  creates/overwrites a fileee
            "-c" => create::create_cmd(args.next(), args.next()),

            // deletes specified file
            "-d" => delete::delete_cmd(args.next()),

            // searches a file on a given path (default ignoring some hidden & known folders)
            "-s" => search::search_cmd(args.next(), args.next(), args.next()),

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
