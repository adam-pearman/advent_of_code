use std::collections::HashSet;

type Point = (i32, i32);

fn parse_grid(input: &str) -> HashSet<Point> {
    input
        .lines()
        .enumerate()
        .flat_map(|(r, line)| {
            line.chars()
                .enumerate()
                .filter(|&(_, ch)| ch == '#')
                .map(move |(c, _)| (r as i32, c as i32))
        })
        .collect()
}

fn is_square((r, c): Point, len: i32, grid: &HashSet<Point>) -> bool {
    grid.contains(&(r, c + len))
        && grid.contains(&(r + len, c + len))
        && grid.contains(&(r + len, c))
}

fn completes_square((r1, c1): Point, (r2, c2): Point, grid: &HashSet<Point>) -> bool {
    let dr = r2 - r1;
    let dc = c2 - c1;

    // Treat a -> b as one edge of a square, then turn 90° to find the other
    // two corners. Walking round a square gives four edges, and exactly one
    // of them points down and not left (dr > 0, dc >= 0). Accepting only
    // that direction counts each square once. This also rules out a == b.
    if dr <= 0 || dc < 0 {
        return false;
    }

    let r3 = r2 + dc;
    let c3 = c2 - dr;
    let r4 = r3 - dr;
    let c4 = c3 - dc;

    grid.contains(&(r3, c3)) && grid.contains(&(r4, c4))
}

fn part1(input: &str) -> usize {
    let row_count = input.lines().count() as i32;
    let grid = parse_grid(input);

    grid.iter()
        .map(|&cell| {
            (1..row_count)
                .filter(|&len| is_square(cell, len, &grid))
                .count()
        })
        .sum()
}

fn part2(input: &str) -> usize {
    let grid = parse_grid(input);

    grid.iter()
        .flat_map(|&a| grid.iter().map(move |&b| (a, b)))
        .filter(|&(a, b)| completes_square(a, b, &grid))
        .count()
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
        let example = "\
#.###
.##.#
##.##
.#.#.
.##.#";

        assert_eq!(part1(example), 1);
    }

    #[test]
    fn part1_example_2() {
        let example = "\
.##..
.##.#
.....
#.##.
..##.";

        assert_eq!(part1(example), 2);
    }

    #[test]
    fn part1_example_3() {
        let example = "\
#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(part1(example), 5);
    }

    #[test]
    fn part1_example_4() {
        let example = "\
#####
#####
#####
#####
#####";

        assert_eq!(part1(example), 30);
    }

    #[test]
    fn part2_example_1() {
        let example = "\
....#..
.......
#......
.......
......#
.......
..#....";

        assert_eq!(part2(example), 1);
    }

    #[test]
    fn part2_example_2() {
        let example = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

        assert_eq!(part2(example), 6);
    }

    #[test]
    fn part2_example_3() {
        let example = "\
#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(part2(example), 5);
    }

    #[test]
    fn part2_example_4() {
        let example = "\
#######
#######
#######
#######
#######
#######
#######";

        assert_eq!(part2(example), 196);
    }
}
