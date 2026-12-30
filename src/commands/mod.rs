use std::env;

mod create;
mod delete;
mod grep;
mod help;
mod read;
mod search;

pub fn main() {
    let mut args = env::args().skip(1).peekable();

    let Some(arg) = args.next() else {
        help::help_cmd();
        return;
    };
    //
    match arg.as_str() {
        //
        "-r" => read::read_cmd(args.next()),

        "-c" => create::create_cmd(args.next(), args.next()),

        "-d" => delete::delete_cmd(args.next()),

        "-s" => search::search_cmd(args.next(), args.next(), args.next_if_eq("--all")),

        "-g" => grep::grep_cmd(args.next(), args.next(), args.next_if_eq("--all")),

        "-h" | "-help" | "--help" => help::help_cmd(),
        "-V" | "-version" | "--version" => println!("ogsrch {}", env!("CARGO_PKG_VERSION")),

        "piyush" => println!("Merry Christmas. This project has started today on 25 Dec 2026."),

        other => {
            eprintln!("COMMAND NOT AVAILABLE : {other}");
            println!();
            help::help_cmd();
            return;
        }
    }
}
