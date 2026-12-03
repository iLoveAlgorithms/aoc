use std::fs::read_to_string;

fn main() -> std::io::Result<()> {
    let program: String = read_to_string("./input.txt")?;

    println!("{}", part1(&program));
    println!("{}", part2(&program));
    
    Ok(())
}

pub fn part1(program: &String) -> i32 {
    const PATTERN: &str = "roygbv";

    // Part 1
    let mut distance = 0;
    let mut current_pos = 'r';
    for step in program.chars() {
        if step == current_pos {
            distance += PATTERN.len();
        } else {
            distance += (PATTERN.len() + 
                PATTERN.find(step).expect("Is a value in PATTERN") -
                PATTERN.find(current_pos).expect("Also value in PATTERN"))
                .rem_euclid(PATTERN.len());
            current_pos = step;
        }
    }
    distance as i32
}

pub fn part2(program: &String) -> i32 {
    const PATTERN: &str = "roygbv";
    let final_colour =
        PATTERN.len() - 
        PATTERN.chars().rev().position(|c| !program.contains(c)).unwrap_or(1);
    println!("{}", final_colour);
    let distance = program.len() * PATTERN.len() - final_colour;
    distance as i32
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn example() {
        // Part 1
        let input = String::from("roygbv");
        assert_eq!(11, part1(&input));

        let input = String::from("vbgyor");
        assert_eq!(30, part1(&input));

        let input = String::from("vvvvvv");
        assert_eq!(35, part1(&input));

        // Part 2
        let input = String::from("vrvbvg");
        assert_eq!(33, part2(&input));

        let input = String::from("groovyyoyo");
        assert_eq!(55, part2(&input));

        let input = String::from("roygbvroygbvroygbv");
        assert_eq!(103, part2(&input));
    }
}
