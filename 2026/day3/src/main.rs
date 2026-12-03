use std::fs::read_to_string;

fn main() -> std::io::Result<()> {
    let ids: String = read_to_string("./input.txt")?;

    println!("{}", part1(&ids));
    println!("{}", part2(&ids));
    Ok(())
}

pub fn part1(ids: &str) -> i32 {
    let matrix: Vec<Vec<char>> = ids
        .lines()
        .map(|line| line.chars().collect())
        .collect();
    let height = matrix.len();
    let width = matrix[0].len();

    let mut count = 0;
    for i in 0..height {
        for j in 0..width {
            if matrix[i][j] == '#' {
                for k in (j + 1)..width {
                    let length = k - j; 
                    if
                        i + length < height &&
                        matrix[i][k] == '#' &&
                        matrix[i + length][j] == '#' &&
                        matrix[i + length][k] == '#'
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

pub fn part2(ids: &str) -> i32 {
    0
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

    
}

