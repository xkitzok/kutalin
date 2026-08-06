use std::io;
#[derive(Debug, Clone)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

fn main() {
    let p : () = Point { x: 30, y: 40 };
    p.x;
    std::process::exit(0);
}

