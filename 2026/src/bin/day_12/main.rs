use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

type Grid = Vec<Vec<char>>;
type Value = i64;
type Position = (usize, usize);
type Distances = [[Option<Value>; 4]; 4];

const EXPANSIONS: usize = 8;

fn parse_grid(input: &str) -> Grid {
    input.lines().map(|line| line.chars().collect()).collect()
}

struct Room {
    name: char,
    recursive_grid: Grid,
    mundane_grid: Grid,
}

impl Room {
    fn parse(input: &str) -> Self {
        let blocks: Vec<&str> = input.split("\n\n").collect();

        let name = blocks[0]
            .strip_prefix("Room \"")
            .unwrap()
            .strip_suffix("\":")
            .unwrap()
            .chars()
            .next()
            .unwrap();

        Self {
            name,
            recursive_grid: parse_grid(blocks[1]),
            mundane_grid: parse_grid(blocks[2]),
        }
    }
}

fn parse_rooms(input: &str) -> HashMap<char, Room> {
    input
        .split("\n\n\n")
        .map(Room::parse)
        .map(|room| (room.name, room))
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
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

    fn opposite(self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Right => Direction::Left,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
        }
    }

    fn delta(self) -> (isize, isize) {
        match self {
            Direction::Up => (-1, 0),
            Direction::Right => (0, 1),
            Direction::Down => (1, 0),
            Direction::Left => (0, -1),
        }
    }

    fn doorway(self, size: usize) -> Position {
        let middle = size / 2;
        match self {
            Direction::Up => (0, middle),
            Direction::Right => (middle, size - 1),
            Direction::Down => (size - 1, middle),
            Direction::Left => (middle, 0),
        }
    }
}

fn step(position: Position, direction: Direction, size: usize) -> Option<Position> {
    let (row_delta, col_delta) = direction.delta();
    let row = position.0.checked_add_signed(row_delta)?;
    let col = position.1.checked_add_signed(col_delta)?;
    (row < size && col < size).then_some((row, col))
}

fn mundane_distances(grid: &Grid) -> Distances {
    let size = grid.len();
    let mut distances = [[None; 4]; 4];

    for from in Direction::ALL {
        let start = from.doorway(size);
        let mut steps = HashMap::from([(start, 0)]);
        let mut queue = VecDeque::from([start]);

        while let Some(position) = queue.pop_front() {
            for direction in Direction::ALL {
                if let Some(next) = step(position, direction, size)
                    && grid[next.0][next.1] == '.'
                    && !steps.contains_key(&next)
                {
                    steps.insert(next, steps[&position] + 1);
                    queue.push_back(next);
                }
            }
        }

        for to in Direction::ALL {
            distances[from as usize][to as usize] = steps.get(&to.doorway(size)).copied();
        }
    }

    distances
}

fn block_distances(grid: &Grid, inner: &HashMap<char, Distances>) -> Distances {
    let size = grid.len();
    let mut distances = [[None; 4]; 4];

    for from in Direction::ALL {
        let start = (from.doorway(size), from);
        let mut best = HashMap::from([(start, 0)]);
        let mut queue = BinaryHeap::from([Reverse((0, start))]);

        while let Some(Reverse((steps, (position, side)))) = queue.pop() {
            if steps > best[&(position, side)] {
                continue;
            }

            let room = &inner[&grid[position.0][position.1]];
            let mut moves = Vec::new();

            for other in Direction::ALL {
                if let Some(cost) = room[side as usize][other as usize] {
                    moves.push(((position, other), steps + cost));
                }
            }

            if let Some(next) = step(position, side, size) {
                moves.push(((next, side.opposite()), steps + 1));
            }

            for (state, new_steps) in moves {
                if best.get(&state).is_none_or(|&known| new_steps < known) {
                    best.insert(state, new_steps);
                    queue.push(Reverse((new_steps, state)));
                }
            }
        }

        for to in Direction::ALL {
            distances[from as usize][to as usize] = best.get(&(to.doorway(size), to)).copied();
        }
    }

    distances
}

fn fewest_steps(input: &str, expansions: usize) -> Value {
    let rooms = parse_rooms(input);

    let mut distances: HashMap<char, Distances> = rooms
        .iter()
        .map(|(&name, room)| (name, mundane_distances(&room.mundane_grid)))
        .collect();

    for _ in 0..=expansions {
        distances = rooms
            .iter()
            .map(|(&name, room)| (name, block_distances(&room.recursive_grid, &distances)))
            .collect();
    }

    distances[&'T'][Direction::Left as usize][Direction::Right as usize].unwrap()
}

fn solve(input: &str) -> Value {
    fewest_steps(input, EXPANSIONS)
}

fn main() {
    let input = include_str!("input.txt").trim();
    println!("Solution: {}", solve(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##";

    #[test]
    fn no_expansions_example() {
        assert_eq!(fewest_steps(EXAMPLE, 0), 40);
    }

    #[test]
    fn solve_example() {
        assert_eq!(solve(EXAMPLE), 19_472_200);
    }
}
