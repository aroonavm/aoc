use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let mut position: i32 = 50;
    let mut password: i32 = 0;
    let fs_reader = BufReader::new(File::open("src/2025/day1/input.txt").unwrap());
    for line in fs_reader.lines() {
        let line = line.unwrap();
        let (direction, distance) = line.split_at(1);
        let distance: i32 = distance.parse().unwrap();
        if direction == "L" {
            position = (position - distance) % 100
        } else {
            position = (position + distance) % 100
        }
        if position == 0 {
            password += 1
        }
        // io::stdin().read_line();
    }
    println!("password={password}");
}
