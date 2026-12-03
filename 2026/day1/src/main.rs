use std::fs::read_to_string;

use std::collections::HashMap;

fn main() -> std::io::Result<()> {
    let ids: String = read_to_string("./input.txt")?;

    println!("{}", part1(&ids));
    println!("{}", part2(&ids));
    Ok(())
}

pub fn part1(ids: &String) -> i32 {
    let vals = get_sorted_values(ids);
    let keys: Vec<i32> = vals.iter().rev().map(|&(key, _)| key).collect();
    keys.iter().copied().take(3).reduce(|acc, x| acc * x).unwrap()
}

pub fn part2(ids: &String) -> i32 {
    let vals = get_sorted_values(ids);
    let keys: Vec<i32> = vals.iter().map(|&(key, _)| key).collect();
    keys.iter().copied().take(3).reduce(|acc, x| acc * x).unwrap()
}

pub fn get_sorted_values(ids: &String) -> Vec<(i32, i32)> {
    let mut counts: HashMap<i32, i32> = HashMap::new();
    for id in ids.lines() {
        counts.entry(id.parse().expect("Num"))
            .and_modify(|count| *count += 1 )
            .or_insert(1);
    }

    let mut vals: Vec<_> = counts.into_iter().collect();
    vals.sort_unstable_by_key(|(_, val)| *val);
    vals
}


#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_part1() {
        let input = read_to_string("./test.txt").expect("Real file");
        assert_eq!(part1(&input), 186276);
    }

    #[test]
    fn test_part2() {
        let input = read_to_string("./test.txt").expect("Real file");
        assert_eq!(part2(&input), 193050);
    }
}
