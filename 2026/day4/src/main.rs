use std::fs::read_to_string;

fn main() -> std::io::Result<()> {
    let barcodes: String = read_to_string("./input.txt")?;

    println!("{}", part1(&barcodes));
    // println!("{}", part2(&barcodes));
    Ok(())
}

pub fn part1(barcodes: &str) -> i32 {
    barcodes.lines().fold(0, |acc, barcode| {
        let min_length = (1..=barcode.len()).find(|n| {
            let mut occupied: Vec<Option<char>> = vec![None; *n];
            for c in barcode.chars().enumerate() {
                if c.1 == '?' {
                    continue;
                }
                
                match occupied[c.0 % n] {
                    None => occupied[c.0 % n] = Some(c.1),
                    Some(val) if val != c.1 => return false,
                    _ => (),
                }
            }
            true
        }).unwrap_or(1);
        acc + min_length as i32
    })
}

// pub fn part2(blah: &str) -> i32 {
//     todo!();
// }

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn part1_single_barcodes() {
        let input = "rgbrgbrgbr";
        assert_eq!(part1(&input), 3, "RGB");

        let input = "?rv";
        assert_eq!(part1(&input), 2, "connected colours");

        let input = "o??v???y";
        assert_eq!(part1(&input), 5, "Spaced");

        let input = "??bg?v??";
        assert_eq!(part1(&input), 4, "bvbg");

        let input = "??b?????";
        assert_eq!(part1(&input), 1, "Single colour marked");

        let input = "???";
        assert_eq!(part1(&input), 1, "Question mark only");
    }

    #[test]
    fn part1_group() {
        let input = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        assert_eq!(part1(&input), 16, "Multiple barcodes");

    }



    // #[test]
    // fn test_part2() {
    //     todo!();
    //     let teststr = "FOO";
    //     assert_eq!(part2(&teststr), 0, "Test_name");
    // }
}