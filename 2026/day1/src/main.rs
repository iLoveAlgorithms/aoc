use std::fs::File;
use std::io::{self, BufRead};

use std::collections::HashMap;

fn main() -> std::io::Result<()> {
    let file = File::open("./input.txt")?;
    let reader = io::BufReader::new(file);

    let mut counts: HashMap<i32, i32> = HashMap::new();
    for line in reader.lines() {
        let line = line?; // Handle possible I/O errors
        counts.entry(line.parse().expect("Num"))
            .and_modify(|count| *count += 1 )
            .or_insert(1);
    }

    let mut vals: Vec<_> = counts.iter().collect();
    vals.sort_unstable_by_key(|(_, val)| **val);

    // Part 1
    let keys: Vec<i32> = vals.iter().rev().map(|&(&key, _)| key).collect();
    let top3 = keys.iter().copied().take(3).reduce(|acc, x| acc * x).unwrap();
    println!("{:?}", top3);

    // Part 2
    let keys: Vec<i32> = keys.into_iter().rev().collect();
    let bottom_3 = keys.iter().copied().take(3).reduce(|acc, x| acc * x).unwrap();
    println!("{:?}", bottom_3);

    Ok(())
}