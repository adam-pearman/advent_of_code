fn count_steps(instructions: impl IntoIterator<Item = char>) -> u64 {
    let mut ring = "roygbv".chars().cycle();
    ring.next();

    let mut result = 0;

    for instruction in instructions {
        let steps = ring
            .position(|waypoint| waypoint == instruction)
            .expect("cycle only ends on match");
        result += steps as u64 + 1;
    }

    result
}

fn part1(input: &str) -> u64 {
    count_steps(input.chars())
}

fn part2(input: &str) -> u64 {
    let mut instructions: Vec<char> = input.chars().collect();
    instructions.sort_by_key(|&c| "rvbgyo".find(c));

    count_steps(instructions)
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
    fn part1_example_1() {
        assert_eq!(part1("obbvb"), 16);
    }

    #[test]
    fn part1_example_2() {
        assert_eq!(part1("roygbv"), 11);
    }

    #[test]
    fn part1_example_3() {
        assert_eq!(part1("vbgyor"), 30);
    }

    #[test]
    fn part1_example_4() {
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn part2_example_1() {
        assert_eq!(part2("rybryb"), 32);
    }

    #[test]
    fn part2_example_2() {
        assert_eq!(part2("vrvbvg"), 33);
    }

    #[test]
    fn part2_example_3() {
        assert_eq!(part2("groovyyoyo"), 55);
    }

    #[test]
    fn part2_example_4() {
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
