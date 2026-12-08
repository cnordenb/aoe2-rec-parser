use std::fs;
use std::path::{Path, PathBuf};

const BLOCK_OPENER: &str = concat!("/", "*");

fn rust_files(folder: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path());
    entries
        .flat_map(|path| if path.is_dir() { rust_files(&path) } else { vec![path] })
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
        .collect()
}

fn has_comment(path: &Path) -> bool {
    let text = fs::read_to_string(path).unwrap();
    text.lines().any(|line| line.trim_start().starts_with("//") || line.contains(BLOCK_OPENER))
}

#[test]
fn test_215_the_code_has_no_comments() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let files = ["src", "tests"].iter().flat_map(|folder| rust_files(&root.join(folder)));
    let named = files.filter(|path| has_comment(path)).map(|path| path.display().to_string());
    let commented: Vec<String> = named.collect();
    assert_eq!(commented, Vec::<String>::new());
}

fn starts_function(line: &str) -> bool {
    let words: Vec<&str> = line.split_whitespace().take_while(|word| !word.contains('(')).collect();
    words.contains(&"fn") && line.trim_end().ends_with('{')
}

fn long_functions(path: &Path) -> Vec<String> {
    let text = fs::read_to_string(path).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let mut found = Vec::new();
    for (start, line) in lines.iter().enumerate().filter(|(_, line)| starts_function(line)) {
        let indent = line.len() - line.trim_start().len();
        let closing = format!("{}}}", " ".repeat(indent));
        let end = lines[start..].iter().position(|l| l.trim_end() == closing).map_or(lines.len(), |n| start + n);
        if end - start + 1 > 60 {
            found.push(format!("{}:{}", path.display(), start + 1));
        }
    }
    found
}

#[test]
fn test_214_no_function_is_longer_than_60_lines() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let files = ["src", "tests"].iter().flat_map(|folder| rust_files(&root.join(folder)));
    let long: Vec<String> = files.flat_map(|path| long_functions(&path)).collect();
    assert_eq!(long, Vec::<String>::new());
}
