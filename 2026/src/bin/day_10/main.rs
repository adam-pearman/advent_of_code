use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashSet, VecDeque},
};

type Coordinates = (usize, usize);
type Grid = Vec<Vec<char>>;
type Positions = Vec<Coordinates>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Right,
    Down,
    Left,
}

impl Direction {
    const ALL: [Direction; 4] = [
        Direction::Up,
        Direction::Right,
        Direction::Down,
        Direction::Left,
    ];
}

struct Region {
    grid: Grid,
    robots: Vec<Coordinates>,
    shelters: Vec<Coordinates>,
    width: usize,
    height: usize,
}

impl Region {
    fn parse(input: &str) -> Self {
        let mut grid: Grid = Vec::new();
        let mut robots = Vec::new();
        let mut shelters = Vec::new();

        for (row, line) in input.lines().enumerate() {
            for (col, tile) in line.chars().enumerate() {
                match tile {
                    '@' => robots.push((row, col)),
                    'S' => shelters.push((row, col)),
                    _ => {}
                }
            }
            grid.push(line.chars().collect());
        }

        let height = grid.len();
        let width = grid[0].len();

        Self {
            grid,
            robots,
            shelters,
            width,
            height,
        }
    }

    fn total_distance(&self) -> usize {
        let distances = self.shelter_distances();
        self.robots
            .iter()
            .map(|&(row, col)| distances[row][col])
            .sum()
    }

    fn step(&self, (row, col): Coordinates, direction: Direction) -> Option<Coordinates> {
        let (row, col) = match direction {
            Direction::Up => (row.checked_sub(1)?, col),
            Direction::Right => (row, col + 1),
            Direction::Down => (row + 1, col),
            Direction::Left => (row, col.checked_sub(1)?),
        };

        (row < self.height && col < self.width).then_some((row, col))
    }

    fn move_all(&self, positions: &Positions, direction: Direction) -> Positions {
        positions
            .iter()
            .map(|&position| {
                self.step(position, direction)
                    .filter(|&(row, col)| self.grid[row][col] != '#')
                    .unwrap_or(position)
            })
            .collect()
    }

    fn all_sheltered(&self, positions: &Positions) -> bool {
        positions
            .iter()
            .all(|&(row, col)| self.grid[row][col] == 'S')
    }

    fn shelter_distances(&self) -> Vec<Vec<usize>> {
        let mut distances = vec![vec![usize::MAX; self.width]; self.height];
        let mut queue = VecDeque::new();

        for &(row, col) in &self.shelters {
            distances[row][col] = 0;
            queue.push_back((row, col));
        }

        while let Some((row, col)) = queue.pop_front() {
            for direction in Direction::ALL {
                let Some((next_row, next_col)) = self.step((row, col), direction) else {
                    continue;
                };
                if self.grid[next_row][next_col] == '#'
                    || distances[next_row][next_col] != usize::MAX
                {
                    continue;
                }
                distances[next_row][next_col] = distances[row][col] + 1;
                queue.push_back((next_row, next_col));
            }
        }

        distances
    }

    fn fewest_instructions(&self) -> usize {
        let distances = self.shelter_distances();
        let estimate = |positions: &Positions| {
            positions
                .iter()
                .map(|&(row, col)| distances[row][col])
                .max()
                .unwrap_or(0)
        };

        let start = self.robots.clone();
        let mut seen = HashSet::new();
        let mut queue = BinaryHeap::from([Reverse((estimate(&start), 0, start))]);

        while let Some(Reverse((_, instructions, positions))) = queue.pop() {
            if !seen.insert(positions.clone()) {
                continue;
            }

            if self.all_sheltered(&positions) {
                return instructions;
            }

            for direction in Direction::ALL {
                let next = self.move_all(&positions, direction);
                if !seen.contains(&next) {
                    let priority = instructions + 1 + estimate(&next);
                    queue.push(Reverse((priority, instructions + 1, next)));
                }
            }
        }

        panic!("the robots can never all be sheltered at once")
    }
}

fn parse_regions(input: &str) -> Vec<Region> {
    input.split("\n\n").map(Region::parse).collect()
}

fn part1(input: &str) -> usize {
    parse_regions(input)
        .iter()
        .map(Region::total_distance)
        .product()
}

fn part2(input: &str) -> usize {
    parse_regions(input)
        .iter()
        .map(Region::fewest_instructions)
        .product()
}

fn main() {
    let input = include_str!("input.txt").trim();
    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const SINGLE_REGION: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";

    const MULTI_REGION: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test]
    fn part1_single_region() {
        assert_eq!(part1(SINGLE_REGION), 28);
    }

    #[test]
    fn part1_multi_region() {
        assert_eq!(part1(MULTI_REGION), 48_384);
    }

    #[test]
    fn part2_single_region() {
        assert_eq!(part2(SINGLE_REGION), 21);
    }

    #[test]
    fn part2_multi_region() {
        assert_eq!(part2(MULTI_REGION), 11_424);
    }
}
