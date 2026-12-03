use std::fs::read_to_string;

use std::collections::HashSet;

fn main() -> std::io::Result<()> {
    let ids: String = read_to_string("./input.txt")?;

    println!("{}", part1(&ids));
    println!("{}", part2(&ids));
    Ok(())
}

pub fn part1(ids: &str) -> i32 {
    let trees: HashSet<(usize, usize)> = ids
        .lines()
        .enumerate()
        .flat_map(|(i, line)| {
            line
                .chars()
                .enumerate()
                .filter(|(_, c)| *c == '#')
                .map(move |(j, _)| (i, j))
        })
        .collect();
    
    let mut count = 0;
    for (i1, j1) in &trees {
        for (i2, j2) in &trees {
            if i1 < i2 && j1 < j2 && i2 - i1 == j2 - j1 {
                if 
                    trees.contains(&(*i1, *j2)) &&
                    trees.contains(&(*i2, *j1))
                {
                    count += 1;
                }
            }
        }
    }
    count
}

pub fn part2(ids: &str) -> i32 {
    // let height = ids.lines().count();
    // let width = ids.lines().next().unwrap().chars().count();
    let trees: HashSet<(usize, usize)> = ids
        .lines()
        .enumerate()
        .flat_map(|(i, line)| {
            line
                .chars()
                .enumerate()
                .filter(|(_, c)| *c == '#')
                .map(move |(j, _)| (i, j))
        })
        .collect();
    
    let mut count = 0;
    for (i1, j1) in &trees {
        for (i2, j2) in &trees {
            if (i1, j1) != (i2, j2) && i1 >= i2 && j1 < j2 {
                let i_diff = i1 - i2;
                let j_diff = j2 - j1;
                if 
                    *i2 >= j_diff && *j1 >= i_diff &&
                    trees.contains(&(i1 - j_diff, j1 - i_diff)) &&
                    trees.contains(&(i2 - j_diff, j2 - i_diff))
                {
                    count += 1;
                }
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_part1() {
        let case_one_square = [
            ("a", GRID_1A),
            ("b", GRID_1B),
            ("c", GRID_1C),
            ("d", GRID_1D),
        ];

        for (name, grid) in case_one_square {
            assert_eq!(part1(&grid), 1, "Grid {name}");
        }

        let case_two_square = [
            ("e", GRID_1E),
            ("f", GRID_1F),
            ("g", GRID_1G),
            ("h", GRID_1H),
        ];

        for (name, grid) in case_two_square {
            assert_eq!(part1(&grid), 2, "Grid {name}");
        }

        assert_eq!(part1(&GRID_1I), 5, "Grid i");
        assert_eq!(part1(&GRID_1J), 30, "Grid j");
    }

    #[test]
    fn test_part2() {
        let case_one_square = [
            ("a", GRID_2A),
            ("b", GRID_2B),
            ("c", GRID_2C),
            ("d", GRID_2D),
        ];

        for (name, grid) in case_one_square {
            assert_eq!(part2(&grid), 1, "Grid {name}");
        }

        let case_six_square = [
            ("e", GRID_2E),
            ("f", GRID_2F),
        ];

        for (name, grid) in case_six_square {
            assert_eq!(part2(&grid), 6, "Grid {name}");
        }

        assert_eq!(part2(&GRID_2G), 5, "Grid g");
        assert_eq!(part2(&GRID_2H), 196, "Grid h");
    }

    const GRID_1A: &str = "\
#...#
.....
.....
.....
#...#";

    const GRID_1B: &str = "\
.#..#
.....
.....
.#..#
.....
.....";

    const GRID_1C: &str = "\
.....
.##..
.##..
.....
#.###";

    const GRID_1D: &str = "\
.##.#
##.##
.#.#.
.##.#";

    const GRID_1E: &str = "\
#..#
.##.
.##.
#..#";

    const GRID_1F: &str = "\
#...#
.....
..#.#
.....
#.#.#";

    const GRID_1G: &str = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

    const GRID_1H: &str = "\
.##..
.##.#
.....
#.##.
..##.";

    const GRID_1I: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#";

    const GRID_1J: &str = "\
#####
#####
#####
#####
#####";

    const GRID_2A: &str = "\
#...#
.....
.....
.....
#...#";

    const GRID_2B: &str = "\
.#...
....#
.....
#....
...#.";

    const GRID_2C: &str = "\
..#..
.....
#...#
.....
..#..";

    const GRID_2D: &str = "\
....#..
.......
#......
.......
......#
.......
..#....";

    const GRID_2E: &str = "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

    const GRID_2F: &str = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

    const GRID_2G: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#";

    const GRID_2H: &str = "\
#######
#######
#######
#######
#######
#######
#######";

}

