type Value = u64;
type Tile = (usize, usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Trace {
    Blocked,
    Damaged,
    Vertical,
    Horizontal,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Trace {
    const SHAPES: [Trace; 6] = [
        Trace::Vertical,
        Trace::Horizontal,
        Trace::TopLeft,
        Trace::TopRight,
        Trace::BottomLeft,
        Trace::BottomRight,
    ];

    fn from_tile(tile: char) -> Self {
        match tile {
            '#' => Self::Blocked,
            '.' => Self::Damaged,
            '|' => Self::Vertical,
            '-' => Self::Horizontal,
            'F' => Self::TopLeft,
            '7' => Self::TopRight,
            'L' => Self::BottomLeft,
            'J' => Self::BottomRight,
            _ => panic!("cannot parse tile {tile:?}"),
        }
    }

    fn connects(self, direction: Direction) -> bool {
        use Direction::*;
        matches!(
            (self, direction),
            (Self::Vertical, Top | Bottom)
                | (Self::Horizontal, Left | Right)
                | (Self::TopLeft, Bottom | Right)
                | (Self::TopRight, Bottom | Left)
                | (Self::BottomLeft, Top | Right)
                | (Self::BottomRight, Top | Left)
        )
    }

    fn time_to_print(self, row: usize, col: usize) -> Value {
        let factor = 1 + row as Value + col as Value * 1000;
        match self {
            Self::Blocked | Self::Damaged => 0,
            Self::Vertical => 2 * factor,
            Self::Horizontal => 3 * factor,
            Self::TopLeft => 5 * factor,
            Self::TopRight => 7 * factor,
            Self::BottomLeft => 11 * factor,
            Self::BottomRight => 13 * factor,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Top,
    Right,
    Bottom,
    Left,
}

impl Direction {
    const ALL: [Direction; 4] = [
        Direction::Top,
        Direction::Right,
        Direction::Bottom,
        Direction::Left,
    ];

    fn opposite(self) -> Self {
        match self {
            Self::Top => Self::Bottom,
            Self::Right => Self::Left,
            Self::Bottom => Self::Top,
            Self::Left => Self::Right,
        }
    }
}

#[derive(Clone)]
struct Board {
    options: Vec<Vec<Vec<Trace>>>,
    height: usize,
    width: usize,
}

impl Board {
    fn parse(input: &str) -> Self {
        let options: Vec<Vec<Vec<Trace>>> = input
            .lines()
            .map(|line| {
                line.chars()
                    .map(|tile| match Trace::from_tile(tile) {
                        Trace::Damaged => Trace::SHAPES.to_vec(),
                        known => vec![known],
                    })
                    .collect()
            })
            .collect();

        let height = options.len();
        let width = options[0].len();

        Self {
            options,
            height,
            width,
        }
    }

    fn tiles(&self) -> impl Iterator<Item = Tile> {
        let width = self.width;
        (0..self.height).flat_map(move |row| (0..width).map(move |col| (row, col)))
    }

    fn neighbour(&self, (row, col): Tile, direction: Direction) -> Option<Tile> {
        let (row, col) = match direction {
            Direction::Top => (row.checked_sub(1)?, col),
            Direction::Right => (row, col + 1),
            Direction::Bottom => (row + 1, col),
            Direction::Left => (row, col.checked_sub(1)?),
        };

        (row < self.height && col < self.width).then_some((row, col))
    }

    fn neighbours(&self, tile: Tile) -> impl Iterator<Item = Tile> {
        Direction::ALL
            .into_iter()
            .filter_map(move |direction| self.neighbour(tile, direction))
    }

    fn shapes(&self, (row, col): Tile) -> &[Trace] {
        &self.options[row][col]
    }

    fn only_shape(&self, tile: Tile) -> Option<Trace> {
        match self.shapes(tile) {
            [only] => Some(*only),
            _ => None,
        }
    }

    fn fits(&self, tile: Tile, shape: Trace) -> bool {
        Direction::ALL.into_iter().all(|direction| {
            let points_there = shape.connects(direction);

            match self.neighbour(tile, direction) {
                None => !points_there,
                Some(next) => self
                    .shapes(next)
                    .iter()
                    .any(|other| other.connects(direction.opposite()) == points_there),
            }
        })
    }

    fn narrow(&mut self, mut to_check: Vec<Tile>) -> bool {
        while let Some(tile) = to_check.pop() {
            let kept: Vec<Trace> = self
                .shapes(tile)
                .iter()
                .copied()
                .filter(|&shape| self.fits(tile, shape))
                .collect();

            if kept.is_empty() {
                return false;
            }

            if kept.len() < self.shapes(tile).len() {
                let (row, col) = tile;
                self.options[row][col] = kept;
                to_check.extend(self.neighbours(tile));
            }
        }

        true
    }

    fn narrow_all(&mut self) -> bool {
        let every_tile = self.tiles().collect();
        self.narrow(every_tile)
    }

    fn has_small_loop(&self) -> bool {
        let total_traces = self
            .tiles()
            .filter(|&tile| self.only_shape(tile) != Some(Trace::Blocked))
            .count();

        let mut visited = vec![vec![false; self.width]; self.height];

        for start in self.tiles() {
            if visited[start.0][start.1] {
                continue;
            }
            let Some(shape) = self.only_shape(start) else {
                continue;
            };
            if shape == Trace::Blocked {
                continue;
            }

            visited[start.0][start.1] = true;
            let mut current = start;
            let mut length = 1;

            let mut direction = Direction::ALL
                .into_iter()
                .find(|&d| shape.connects(d))
                .unwrap();

            while let Some(next) = self.neighbour(current, direction) {
                if next == start {
                    if length < total_traces {
                        return true;
                    }
                    break;
                }

                let Some(next_shape) = self.only_shape(next) else {
                    break;
                };

                visited[next.0][next.1] = true;
                length += 1;
                current = next;

                let came_in = direction.opposite();
                direction = Direction::ALL
                    .into_iter()
                    .find(|&d| d != came_in && next_shape.connects(d))
                    .unwrap();
            }
        }

        false
    }

    fn solve(mut self, to_check: Vec<Tile>) -> Option<Self> {
        if !self.narrow(to_check) || self.has_small_loop() {
            return None;
        }

        let Some(tile) = self
            .tiles()
            .filter(|&tile| self.shapes(tile).len() > 1)
            .min_by_key(|&tile| self.shapes(tile).len())
        else {
            return Some(self);
        };

        let (row, col) = tile;

        for shape in self.shapes(tile).to_vec() {
            let mut attempt = self.clone();
            attempt.options[row][col] = vec![shape];

            let next_to = self.neighbours(tile).collect();

            if let Some(solved) = attempt.solve(next_to) {
                return Some(solved);
            }
        }

        None
    }

    fn print_time(&self) -> Value {
        self.tiles()
            .filter_map(|tile| {
                let shape = self.only_shape(tile)?;
                Some(shape.time_to_print(tile.0, tile.1))
            })
            .sum()
    }
}

fn part1(input: &str) -> Value {
    let mut board = Board::parse(input);
    board.narrow_all();
    board.print_time()
}

fn part2(input: &str) -> Value {
    let board = Board::parse(input);
    let every_tile = board.tiles().collect();
    let solved = board
        .solve(every_tile)
        .expect("the board should have a solution");
    solved.print_time()
}

fn main() {
    let input = include_str!("input.txt").trim();
    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const UNDAMAGED_EXAMPLE: &str = "\
F-7
|#|
L-J";

    const SMALL_EXAMPLE: &str = "\
...#..
......
F...F.
L..7..
......
...#..";

    const LARGE_EXAMPLE: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    #[test]
    fn part1_undamaged() {
        assert_eq!(part1(UNDAMAGED_EXAMPLE), 50104);
    }

    #[test]
    fn part1_damaged_small() {
        assert_eq!(part1(SMALL_EXAMPLE), 290521);
    }

    #[test]
    fn part1_damaged_large() {
        assert_eq!(part1(LARGE_EXAMPLE), 1853455);
    }

    #[test]
    fn part2_undamaged() {
        assert_eq!(part2(UNDAMAGED_EXAMPLE), 50104);
    }

    #[test]
    fn part2_damaged_small() {
        assert_eq!(part2(SMALL_EXAMPLE), 662985);
    }

    #[test]
    fn part2_damaged_large() {
        assert_eq!(part2(LARGE_EXAMPLE), 2663193);
    }
}
