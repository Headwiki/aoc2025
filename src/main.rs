use std::fs::File;
use std::io::{self, prelude::*, BufReader};

fn main() -> io::Result<()> {
    let file = File::open("input")?;
    let reader = BufReader::new(file);

	let mut dial = 50;
    let mut password = 0;

    for line in reader.lines() {
        let line = line?;
        
		let dial_turn: i32 = line[1..].parse::<i32>().expect("Failed to parse number") % 100;
		
		match line {
			line if line.starts_with("L") => {
				if dial_turn > dial {
					dial = dial - dial_turn + 100;
				} else {
					dial = dial - dial_turn;
				}
			}
			line if line.starts_with("R") => {
				if dial_turn + dial > 99 {
					dial = dial + dial_turn - 100;
				} else {
					dial = dial + dial_turn;
				}
			}
			_ => panic!("Invalid character input!")
		}
		
		if dial == 0 {
			password = password + 1;
		}
    }

    println!("Password: {}", password);

    Ok(())
}
