use crate::operations::grep;

pub fn grep_cmd(path: Option<String>, text: Option<String>, search_all: Option<String>) {
    let (Some(path), Some(text)) = (path, text) else {
        eprintln!("-g needs a path and the text to search for");
        return;
    };

    let found = grep::grep_op(&path, &text, search_all.as_deref());

    if found.is_empty() {
        eprintln!("Couldn't find \"{text}\" in any file");
        return;
    }

    for line in &found {
        println!("{line}");
    }
}
