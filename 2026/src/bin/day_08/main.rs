const PART2_OFFSET: usize = 100_000_000_000_000;

fn parse_lines(input: &str) -> (Vec<char>, usize, usize) {
    let mut values = input.lines().map(|line| line.split_once(": ").unwrap().1);
    let seed: Vec<char> = values.next().unwrap().chars().collect();
    let start: usize = values.next().unwrap().parse().unwrap();
    let length: usize = values.next().unwrap().parse().unwrap();

    (seed, start, length)
}

fn char_at(seed: &[char], index: usize) -> char {
    if index < seed.len() {
        return seed[index];
    }

    let mut step = 1;
    let mut block_start = seed.len();

    while block_start + step <= index {
        block_start += step;
        step += 1;
    }

    let offset = index - block_start;
    let slice_start = step - 1;
    let from_end = step - 1 - offset;
    let source = slice_start + from_end;

    char_at(seed, source)
}

fn solve(seed: &[char], start: usize, length: usize) -> String {
    let begin = start - 1;
    (begin..begin + length).map(|i| char_at(seed, i)).collect()
}

fn part1(input: &str) -> String {
    let (seed, start, length) = parse_lines(input);
    solve(&seed, start, length)
}

fn part2(input: &str) -> String {
    let (seed, start, length) = parse_lines(input);
    solve(&seed, start + PART2_OFFSET, length)
}

fn main() {
    let input = include_str!("input.txt").trim();
    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "dceacbed");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "edebcaac");
    }
}
