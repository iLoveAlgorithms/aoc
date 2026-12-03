use std::fs::read_to_string;

fn main() -> std::io::Result<()> {
    let program: String = read_to_string("./input.txt")?;

    println!("{}", part1(&program));
    println!("{}", part2(&program));
    
    Ok(())
}

pub fn part1(program: &str) -> i32 {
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

pub fn part2(program: &str) -> i32 {
    const PATTERN: &str = "roygbv";
    let final_colour =
        PATTERN.len() - 
        PATTERN.chars().rev().position(|c| !program.contains(c)).unwrap_or(1);
    let distance = program.len() * PATTERN.len() - final_colour;
    distance as i32
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_part1() {
        let input = "roygbv";
        assert_eq!(part1(&input), 11);

        let input = "vbgyor";
        assert_eq!(part1(&input), 30);

        let input = "vvvvvv";
        assert_eq!(part1(&input), 35);
    }

    #[test]
    fn test_part2() {
        let input = "vrvbvg";
        assert_eq!(part2(&input), 33);

        let input = "groovyyoyo";
        assert_eq!(part2(&input), 55);

        let input = "roygbvroygbvroygbv";
        assert_eq!(part2(&input), 103);
    }
}
