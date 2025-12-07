use std::{io, time};
use std::fs::File;
use std::io::{BufRead, BufReader};

struct Dial {
    position: u32
}

enum DialRotation {
    Left(u32),
    Right(u32)
}

impl Dial {
    fn new() -> Self {
        Self { position: 50 }
    }
    fn rotate(self: &mut Self, direction: DialRotation) -> u32 {    // Meaning of direction: left (toward lower numbers), right (toward higher numbers)
        match direction {
            DialRotation::Left(units) => {
                let zeroes_crossed_full_rotations = units / 100;
                let zeroes_crossed_partial_rotations: u32 = {
                    let units_for_partial_rotation = units.rem_euclid(100);
                    if self.position != 0 && self.position < units_for_partial_rotation { 1 } else { 0 }
                };
                self.position = (self.position as i32 - units as i32).rem_euclid(100) as u32;
                let zero_due_to_final_position = if self.position == 0 { 1 } else { 0 };
                zeroes_crossed_full_rotations + zeroes_crossed_partial_rotations + zero_due_to_final_position
            },
            DialRotation::Right(units) => {
                let zeroes_crossed_full_rotations = units / 100;
                let zeroes_crossed_partial_rotations: u32 = {
                    let units_for_partial_rotation = units.rem_euclid(100);
                    if (100 - self.position) != 0 && (100 - self.position) < units_for_partial_rotation { 1 } else { 0 }
                };
                self.position = (self.position as i32 + units as i32).rem_euclid(100) as u32;
                let zero_due_to_final_position = if self.position == 0 { 1 } else { 0 };
                zeroes_crossed_full_rotations + zeroes_crossed_partial_rotations + zero_due_to_final_position
            },
        }
    }
}

fn main() {
    let start = time::Instant::now();
    let fs_reader = BufReader::new(File::open("src/2025/day1/input.txt").unwrap());
    let mut dial = Dial::new();
    let mut password = 0;
    for line in fs_reader.lines() {
        match line {
            Ok(line) => {
                let (direction, distance) = line.split_at(1);
                let units = distance.parse().unwrap();
                let dial_rotation = if direction.eq("L") {
                    DialRotation::Left(units)
                } else {
                    DialRotation::Right(units)
                };
                password += dial.rotate(dial_rotation);
            },
            Err(err) => println!("Unable to read line. {err:?}")
        }
    }
    println!("password={password}");
    let duration = start.elapsed();
    println!("total_time={}µs", duration.as_micros());
}
