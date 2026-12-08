use std::collections::HashMap;

type Coordinates = (i64, i64);

const EPSILON: f64 = 1e-9;

enum Instruction<'a> {
    At {
        key: &'a str,
        pos: Coordinates,
    },
    From {
        key: &'a str,
        guide: &'a str,
        offset: Coordinates,
    },
    Between {
        key: &'a str,
        a: &'a str,
        b: &'a str,
    },
}

fn parse_coordinates(text: &str) -> Coordinates {
    let (x, y) = text.split_once(",").unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

impl<'a> Instruction<'a> {
    fn parse(line: &'a str) -> Self {
        let (key, rest) = line.split_once(" is ").unwrap();

        if let Some(pos) = rest.strip_prefix("at ") {
            return Self::At {
                key,
                pos: parse_coordinates(pos),
            };
        }

        if let Some(guides) = rest.strip_prefix("between ") {
            let (a, b) = guides.split_once(" and ").unwrap();
            return Self::Between { key, a, b };
        }

        let (offset, guide) = rest.split_once(" from ").unwrap();
        Self::From {
            key,
            guide,
            offset: parse_coordinates(offset),
        }
    }

    fn keys(&self) -> Vec<&'a str> {
        match *self {
            Self::At { key, .. } => vec![key],
            Self::From { key, guide, .. } => vec![key, guide],
            Self::Between { key, a, b } => vec![key, a, b],
        }
    }
}

fn index_keys<'a>(instructions: &[Instruction<'a>]) -> HashMap<&'a str, usize> {
    let mut index = HashMap::new();

    for instruction in instructions {
        for key in instruction.keys() {
            let next = index.len();
            index.entry(key).or_insert(next);
        }
    }

    index
}

fn build_matrix(instructions: &[Instruction], index: &HashMap<&str, usize>) -> Vec<Vec<f64>> {
    let n = index.len();
    let mut matrix = Vec::with_capacity(instructions.len());

    for instruction in instructions {
        let mut row = vec![0.0; n + 2];

        match *instruction {
            Instruction::At { key, pos } => {
                row[index[key]] += 1.0;
                row[n] = pos.0 as f64;
                row[n + 1] = pos.1 as f64;
            }
            Instruction::From { key, guide, offset } => {
                row[index[key]] += 1.0;
                row[index[guide]] -= 1.0;
                row[n] = offset.0 as f64;
                row[n + 1] = offset.1 as f64;
            }
            Instruction::Between { key, a, b } => {
                row[index[key]] += 2.0;
                row[index[a]] -= 1.0;
                row[index[b]] -= 1.0;
            }
        }

        matrix.push(row);
    }

    matrix
}

fn eliminate(matrix: &mut [Vec<f64>], n: usize) {
    let mut pivot_row = 0;

    for col in 0..n {
        let Some(found) = (pivot_row..matrix.len()).find(|&r| matrix[r][col].abs() > EPSILON)
        else {
            continue;
        };

        matrix.swap(pivot_row, found);

        let pivot = matrix[pivot_row][col];
        for value in matrix[pivot_row].iter_mut() {
            *value /= pivot;
        }

        let pivot_values = matrix[pivot_row].clone();
        for (r, row) in matrix.iter_mut().enumerate() {
            if r == pivot_row {
                continue;
            }
            let factor = row[col];
            if factor.abs() > EPSILON {
                for (value, p) in row.iter_mut().zip(&pivot_values) {
                    *value -= factor * p;
                }
            }
        }

        pivot_row += 1;
    }
}

fn read_solution(matrix: &[Vec<f64>], n: usize, col: usize) -> Option<Coordinates> {
    let row = matrix.iter().find(|row| {
        (0..n).all(|c| {
            let expected = if c == col { 1.0 } else { 0.0 };
            (row[c] - expected).abs() < EPSILON
        })
    })?;

    Some((row[n].round() as i64, row[n + 1].round() as i64))
}

struct Positions<'a> {
    index: HashMap<&'a str, usize>,
    matrix: Vec<Vec<f64>>,
}

impl<'a> Positions<'a> {
    fn solve(input: &'a str) -> Self {
        let instructions: Vec<Instruction> = input.lines().map(Instruction::parse).collect();
        let index = index_keys(&instructions);

        let mut matrix = build_matrix(&instructions, &index);
        eliminate(&mut matrix, index.len());

        Self { index, matrix }
    }

    fn get(&self, key: &str) -> Option<Coordinates> {
        let &col = self.index.get(key)?;
        read_solution(&self.matrix, self.index.len(), col)
    }
}

fn main() {
    let input = include_str!("input.txt").trim();
    let positions = Positions::solve(input);

    let (x, y) = positions.get("SHOVEL").expect("SHOVEL can't be determined");
    println!("Part 1: {x},{y}");
    let (x, y) = positions.get("X").expect("X can't be determined");
    println!("Part 2: {x},{y}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn solves_example() {
        assert_eq!(
            Positions::solve(EXAMPLE).get("SHOVEL"),
            Some((10185, 13797))
        );
    }

    #[test]
    fn unconstrained_key_is_none() {
        assert_eq!(Positions::solve(EXAMPLE).get("H"), None);
    }
}
