pub const G: &str = "\x1b[1;32m";
pub const Y: &str = "\x1b[1;33m";
pub const R: &str = "\x1b[1;31m";
pub const RESET: &str = "\x1b[0m";

pub fn lg(msg: &str) {
    println!("{}{}{}", G, msg, RESET);
}
pub fn ly(msg: &str) {
    println!("{}{}{}", Y, msg, RESET);
}
pub fn lr(msg: &str) {
    println!("{}{}{}", R, msg, RESET);
}

pub fn clean_text(value: &str, fallback: &str) -> String {
    let mut text = String::new();
    for ch in value.chars() {
        if "[]|#!@$%^&*()-".contains(ch) {
            text.push(' ');
        } else {
            text.push(ch);
        }
    }
    let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if joined.is_empty() {
        fallback.to_string()
    } else {
        joined
    }
}

pub fn farewell() {
    print!("\r\x1b[K");
    println!("{}{}{}", R, "Script stopped by user", RESET);
}
