use std::{cmp::Reverse, collections::HashMap};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Order {
    MostCommon,
    LeastCommon,
}

fn solve(input: &str, order: Order) -> u64 {
    let mut counter = HashMap::new();

    for num in input.trim().lines().map(|l| l.trim().parse().unwrap()) {
        *counter.entry(num).or_insert(0) += 1;
    }

    let mut counts: Vec<(u64, usize)> = counter.into_iter().collect();

    match order {
        Order::MostCommon => counts.sort_by_key(|&(_, count)| Reverse(count)),
        Order::LeastCommon => counts.sort_by_key(|&(_, count)| count),
    }

    counts.into_iter().take(3).map(|(key, _)| key).product()
}

fn main() {
    let input = include_str!("input.txt");
    println!("Part 1: {}", solve(input, Order::MostCommon));
    println!("Part 2: {}", solve(input, Order::LeastCommon));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
    ";

    #[test]
    fn example_part1() {
        assert_eq!(solve(EXAMPLE, Order::MostCommon), 186276);
    }

    #[test]
    fn example_part2() {
        assert_eq!(solve(EXAMPLE, Order::LeastCommon), 193050);
    }
}
