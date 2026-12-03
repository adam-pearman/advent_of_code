use std::collections::HashSet;

fn parse_grid(input: &str) -> HashSet<(i32, i32)> {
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

fn is_square((r, c): (i32, i32), len: i32, grid: &HashSet<(i32, i32)>) -> bool {
    grid.contains(&(r, c + len))
        && grid.contains(&(r + len, c + len))
        && grid.contains(&(r + len, c))
}

fn completes_square(
    (r1, c1): (i32, i32),
    (r2, c2): (i32, i32),
    grid: &HashSet<(i32, i32)>,
) -> bool {
    let dr = r2 - r1;
    let dc = c2 - c1;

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
    let row_count = input.lines().count();
    let grid = parse_grid(input);

    grid.iter()
        .map(|&cell| {
            (1..row_count)
                .filter(|&len| is_square(cell, len as i32, &grid))
                .count()
        })
        .sum()
}

fn part2(input: &str) -> usize {
    let grid = parse_grid(input);
    let mut count = 0_usize;

    for &a in &grid {
        for &b in &grid {
            if a == b {
                continue;
            }

            if completes_square(a, b, &grid) {
                count += 1;
            }
        }
    }

    count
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
    fn example_part1() {
        let example_1 = "\
#.###
.##.#
##.##
.#.#.
.##.#";

        assert_eq!(part1(example_1), 1);

        let example_2 = "\
.##..
.##.#
.....
#.##.
..##.";

        assert_eq!(part1(example_2), 2);

        let example_3 = "\
#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(part1(example_3), 5);

        let example_4 = "\
#####
#####
#####
#####
#####";

        assert_eq!(part1(example_4), 30);
    }

    #[test]
    fn example_part2() {
        let example_1 = "\
....#..
.......
#......
.......
......#
.......
..#....";

        assert_eq!(part2(example_1), 1);

        let example_2 = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

        assert_eq!(part2(example_2), 6);

        let example_3 = "\
#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(part2(example_3), 5);

        let example_4 = "\
#######
#######
#######
#######
#######
#######
#######";

        assert_eq!(part2(example_4), 196);
    }
}
