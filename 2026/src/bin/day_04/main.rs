fn chars_match(a: char, b: char) -> bool {
    match (a, b) {
        ('?', _) | (_, '?') => true,
        _ => a == b,
    }
}

fn get_instructions_count(barcode: &str) -> usize {
    let barcode: Vec<char> = barcode.chars().collect();

    for i in 1..=barcode.len() {
        // Every pair of characters a multiple of i apart must match
        let fits = (i..barcode.len()).step_by(i).all(|shift| {
            barcode
                .iter()
                .zip(&barcode[shift..])
                .all(|(&a, &b)| chars_match(a, b))
        });

        if fits {
            return i;
        }
    }

    unreachable!("i == barcode.len() always fits")
}

fn part1(input: &str) -> usize {
    input.lines().map(get_instructions_count).sum()
}

fn part2(input: &str) -> usize {
    get_instructions_count(&input.lines().collect::<String>())
}

fn main() {
    let input = include_str!("input.txt").trim();
    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let example = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        assert_eq!(part1(example), 16);
    }

    #[test]
    fn no_wildcards() {
        assert_eq!(get_instructions_count("rgbrgbrgbr"), 3);
    }

    #[test]
    fn leading_wildcard() {
        assert_eq!(get_instructions_count("?rv"), 2);
    }

    #[test]
    fn wildcards_between_letters() {
        assert_eq!(get_instructions_count("o??v???y"), 5);
    }

    #[test]
    fn mostly_wildcards() {
        assert_eq!(get_instructions_count("??bg?v??"), 4);
    }

    #[test]
    fn single_letter_among_wildcards() {
        assert_eq!(get_instructions_count("??b?????"), 1);
    }

    #[test]
    fn all_wildcards() {
        assert_eq!(get_instructions_count("???"), 1);
    }

    #[test]
    fn wildcard_cannot_bridge_letters() {
        assert_eq!(get_instructions_count("o?v"), 3);
    }

    #[test]
    fn part2_example() {
        let example = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        assert_eq!(part2(example), 16);
    }
}
