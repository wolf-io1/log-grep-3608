use std::io::{self, BufRead};

fn main() {
    let tag = "3608";
    let stdin = io::stdin();
    for line in stdin.lock().lines().map_while(Result::ok) {
        if line.contains("ms=") {
            println!("[{tag}] {line}");
        }
    }
}
