use std::{io, time};
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let start = time::Instant::now();
    let mut position: i32 = 50;
    let mut password: i32 = 0;
    let fs_reader = BufReader::new(File::open("src/2025/day1/input.txt").unwrap());
    for line in fs_reader.lines() {
        let line = line.unwrap();
        let (direction, distance) = line.split_at(1);
        let distance: i32 = distance.parse().unwrap();

        // Add the zeroes that we cross during the traversal of full circles
        let possible_complete_rotations = distance/100;
        password += possible_complete_rotations;

        // Add the zeroes that we cross during the traversal of partial circles
        let distance_partial_rotations = distance % 100;
        let is_left_partial_rotation = direction == "L" && position < distance_partial_rotations && position != 0;
        let is_right_partial_rotation = direction == "R" && distance_partial_rotations > (100 - position) && position != 0;
        if is_left_partial_rotation || is_right_partial_rotation {
            password += 1;
        }

        // Add the zeroes where we end up at
        if direction == "L" {
            position = (position - distance).rem_euclid(100);
        } else {
            position = (position + distance).rem_euclid(100)
        }
        if position == 0 {
            password += 1
        }
    }
    println!("password={password}");
    let duration = start.elapsed();
    println!("total_time={}µs", duration.as_micros());
}
