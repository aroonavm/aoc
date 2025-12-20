use std::{io, time};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

/// For profiling with Samply, run: `rm -rf target/ && cargo build --profile profiling --bin 2025_day1_sol3 && samply record --rate 20000 target/profiling/2025_day1_sol3`
/// For running the release build once: `cargo run --profile release --bin 2025_day1_sol3`
/// For calculating the average input/processing times: `./bench.sh "cargo run --profile release --bin 2025_day1_sol3" 50`
struct Position {
    position: u32, total_positions: u32
}

impl Position {
    // These rotation functions return the zeroes that they end up at or the zeroes crossed along the way
    fn rotate_left(self: &mut Self, distance: u32) -> u32 {
        let full_rotations = distance / self.total_positions;
        let zeroes_crossed_partial_rotations = {
            let partial_rotations_distance = distance.rem_euclid(self.total_positions);
            if self.position != 0 && self.position < partial_rotations_distance { 1 } else { 0 }
        };
        self.position = (self.position as i32 - distance as i32).rem_euclid(self.total_positions as i32) as u32;
        let zero_due_to_final_position = if self.position == 0 { 1 } else { 0 };
        full_rotations + zeroes_crossed_partial_rotations + zero_due_to_final_position
    }
    fn rotate_right(self: &mut Self, distance: u32) -> u32 {
        let full_rotations = distance / self.total_positions;
        let zeroes_crossed_partial_rotations = {
            let partial_rotations_distance = distance.rem_euclid(self.total_positions);
            if (self.total_positions - self.position) != 0 && (self.total_positions - self.position) < partial_rotations_distance { 1 }
            else { 0 }
        };
        self.position = (self.position as i32 + distance as i32).rem_euclid(self.total_positions as i32) as u32;
        let zero_due_to_final_position = if self.position == 0 { 1 } else { 0 };
        full_rotations + zeroes_crossed_partial_rotations + zero_due_to_final_position
    }
}

struct Dial { position: Position }

enum DialRotation {
    Left(u32),
    Right(u32)
}
impl FromStr for DialRotation {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (direction, units) = s.split_at(1);
        let units_res = units.parse();
        match units_res {
            Ok(distance) => {
                match direction {
                    "L" => Ok(DialRotation::Left(distance)),
                    "R" => Ok(DialRotation::Right(distance)),
                    _ => Err("Invalid direction found in input".to_string())
                }
            },
            Err(_err) => Err("Invalid no. of units for rotation found in input".to_string())
        }
    }
}

impl Dial {
    fn new(value: u32, total_positions: u32) -> Self {
        Dial {
            position: Position {
                position: value.rem_euclid(total_positions),
                total_positions
            },
        }
    }
    fn rotate(self: &mut Self, rotation: DialRotation) -> u32 {
        match rotation {
            DialRotation::Left(units) => self.position.rotate_left(units),
            DialRotation::Right(units) => self.position.rotate_right(units)
        }
    }
}

fn solve(mut input: impl Iterator<Item = io::Result<String>>) -> Result<u32, String> {
    let mut password = 0;
    let mut dial = Dial::new(50, 100);
    let mut input_nanos = 0u128;
    let mut processing_nanos = 0u128;

    loop {
        let t_io = time::Instant::now();
        let line_res = input.next();
        match line_res {
            Some(line) => {
                let line = line.map_err(|err| format!("Error reading from input: {err}"))?;
                input_nanos += t_io.elapsed().as_nanos();

                let t_proc = time::Instant::now();
                let dial_rotation: Result<DialRotation, _> = line.parse();
                let dial_rotation = dial_rotation.map_err(|err| format!("Error while parsing a particular line in input: {err}"))?;
                password +=dial.rotate(dial_rotation);
                processing_nanos += t_proc.elapsed().as_nanos();
            },
            None => break
        }
    }

    println!("input_time={}µs", input_nanos/1000);
    println!("processing_time={}µs", processing_nanos/1000);
    Ok(password)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let total_time = time::Instant::now();
    let fs_reader = BufReader::new(File::open("src/2025/day1/input.txt")?);
    let password = solve(fs_reader.lines())?;
    println!("password={password:?}");
    println!("total_time={}µs", total_time.elapsed().as_micros());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_example() {
        let fs_reader = BufReader::new(File::open("src/2025/day1/sampleInput.txt").unwrap());
        let password = solve(fs_reader.lines()).unwrap();
        assert_eq!(password, 6);
    }
}
