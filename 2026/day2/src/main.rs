use std::fs::File;
use std::io::{self, BufRead};

fn main() -> std::io::Result<()> {
    let file = File::open("./input.txt")?;
    let reader = io::BufReader::new(file);

    let program: Vec<char> = reader.lines()
        .map(|line| line.unwrap().chars().collect::<Vec<char>>() )
        .flatten().collect();

    const PATTERN: &str = "roygbv";

    // Part 1
    let mut distance = 0;
    let mut current_pos = 'r';
    for step in &program {
        if *step == current_pos {
            distance += PATTERN.len();
        } else {
            distance += (PATTERN.len() + 
                PATTERN.find(*step).expect("Is a value in PATTERN") -
                PATTERN.find(current_pos).expect("Also value in PATTERN"))
                .rem_euclid(PATTERN.len());
            current_pos = *step;
        }
    }

    println!("{:?}", distance);
    
    // Part 2
    let final_colour = 
    PATTERN.len() - 1 - PATTERN.chars().position(|c| program.contains(&c)).unwrap();
    let distance = program.len() * PATTERN.len() - final_colour;
    println!("{:?}", distance);
    
    Ok(())
}
