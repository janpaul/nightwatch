use colored::Colorize;

pub fn info(message: &str) {
    println!("{}", message.yellow());
}

pub fn newline() {
    println!();}

pub fn error(message: &str) {
    println!("{}", message.red().bold());
}