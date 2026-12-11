use std::ops::RangeInclusive;

type Value = i128;
type Counted = (RangeInclusive<Value>, Value);

const BOUND: Value = 10_i128.pow(30);

#[derive(Debug, Clone, Copy)]
enum Operation {
    Add(Value),
    SubtractFrom(Value),
}

impl Operation {
    fn parse(text: &str) -> Self {
        if let Some(amount) = text.strip_prefix("acc + ") {
            Self::Add(amount.parse().unwrap())
        } else if let Some(amount) = text.strip_suffix(" - acc") {
            Self::SubtractFrom(amount.parse().unwrap())
        } else {
            panic!("unknown operation: {text}")
        }
    }

    fn apply(self, acc: Value) -> Value {
        match self {
            Self::Add(amount) => acc + amount,
            Self::SubtractFrom(amount) => amount - acc,
        }
    }

    fn apply_to_range(self, range: RangeInclusive<Value>) -> RangeInclusive<Value> {
        let (start, end) = range.into_inner();

        match self {
            Self::Add(amount) => (start + amount)..=(end + amount),
            Self::SubtractFrom(amount) => (amount - end)..=(amount - start),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Condition {
    Always,
    LessThan(Value),
    GreaterThan(Value),
}

impl Condition {
    fn parse(text: &str) -> Self {
        if let Some(limit) = text.strip_prefix("acc < ") {
            Self::LessThan(limit.parse().unwrap())
        } else if let Some(limit) = text.strip_prefix("acc > ") {
            Self::GreaterThan(limit.parse().unwrap())
        } else {
            panic!("unknown condition: {text}")
        }
    }

    fn holds(self, acc: Value) -> bool {
        match self {
            Self::Always => true,
            Self::LessThan(limit) => acc < limit,
            Self::GreaterThan(limit) => acc > limit,
        }
    }

    fn split_range(
        self,
        range: RangeInclusive<Value>,
    ) -> (RangeInclusive<Value>, RangeInclusive<Value>) {
        let (start, end) = range.into_inner();

        match self {
            Self::Always => (start..=end, end + 1..=end),
            Self::LessThan(limit) => (start..=end.min(limit - 1), start.max(limit)..=end),
            Self::GreaterThan(limit) => (start.max(limit + 1)..=end, start..=end.min(limit)),
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Instruction {
    operation: Operation,
    condition: Condition,
}

impl Instruction {
    fn parse(line: &str) -> Self {
        let text = line.strip_prefix("acc = ").unwrap();
        let (operation, condition) = match text.split_once(" if ") {
            Some((operation, condition)) => (operation, Condition::parse(condition)),
            None => (text, Condition::Always),
        };
        Self {
            operation: Operation::parse(operation),
            condition,
        }
    }
}

fn parse_instructions(input: &str) -> Vec<Instruction> {
    input.lines().map(Instruction::parse).collect()
}

fn run(instructions: &[Instruction], start: Value) -> Value {
    instructions.iter().fold(start, |acc, instruction| {
        if instruction.condition.holds(acc) {
            instruction.operation.apply(acc)
        } else {
            acc
        }
    })
}

fn part1(input: &str) -> Value {
    run(&parse_instructions(input), 2026)
}

fn apply_instruction(instruction: &Instruction, ranges: &[Counted]) -> Vec<Counted> {
    let mut result = Vec::new();

    for (range, count) in ranges {
        let (holds, stays) = instruction.condition.split_range(range.clone());

        if !holds.is_empty() {
            result.push((instruction.operation.apply_to_range(holds), *count));
        }

        if !stays.is_empty() {
            result.push((stays, *count));
        }
    }

    result
}

fn merge(ranges: Vec<Counted>) -> Vec<Counted> {
    let mut events: Vec<(Value, Value)> = Vec::new();

    for (range, count) in ranges {
        let (start, end) = range.into_inner();
        events.push((start, count));
        events.push((end + 1, -count));
    }

    events.sort();

    let mut merged = Vec::new();
    let mut running = 0;

    for pair in events.windows(2) {
        let (position, change) = pair[0];
        let next_position = pair[1].0;
        running += change;

        if running > 0 && next_position > position {
            merged.push((position..=next_position - 1, running));
        }
    }

    merged
}

fn count_reaching(instructions: &[Instruction], target: Value) -> Value {
    let mut ranges = vec![(-BOUND..=BOUND, 1)];

    for instruction in instructions {
        ranges = merge(apply_instruction(instruction, &ranges));
    }

    ranges
        .iter()
        .filter(|(range, _)| range.contains(&target))
        .map(|(_, count)| count)
        .sum()
}

fn part2(input: &str) -> Value {
    count_reaching(&parse_instructions(input), 2026)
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
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 3545);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 40);
    }
}
