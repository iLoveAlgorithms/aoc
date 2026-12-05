use std::fs::read_to_string;

fn main() -> std::io::Result<()> {
    let raw_input: String = read_to_string("./input.txt")?;

    let input = parse_input(&raw_input);
    println!("{}", part1(&input));
    // println!("{}", part2(&input));
    Ok(())
}

pub fn parse_input(raw_input: &str) -> ty {
    todo!();
}

pub fn part1(input: ty) -> i32 {
    todo!();
}

// pub fn part2(input: ty) -> i32 {
    // todo!();
// }

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_part1() {
        todo!();
        let input = "FOO";
        assert_eq!(parse_input(part1(&input)), someval, "Test_name");
    }

    // #[test]
    // fn test_part2() {
    //     todo!();
    //     let input = "FOO";
    //     assert_eq!(parse_input(part2(&input)), someval, "Test_name");
    // }
}
