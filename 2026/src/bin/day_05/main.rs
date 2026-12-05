use std::{collections::HashSet, str::FromStr};

type Value = u64;
const MAX_DISPLAY: Value = 9999;

fn append(a: Value, b: Value) -> Value {
    let result = a.to_string() + &b.to_string();
    result.parse().unwrap()
}

fn replace(value: Value, from: Value, to: Value) -> Value {
    let result = value
        .to_string()
        .replace(&from.to_string(), &to.to_string());
    result.parse().unwrap()
}

fn octal(value: Value) -> Value {
    let result = format!("{value:o}");
    result.parse().unwrap()
}

#[derive(Debug)]
enum Button {
    Append(Value),
    Multiply(Value),
    Divide(Value),
    Replace(Value, Value),
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, value: Value) -> Value {
        match self {
            Self::Append(n) => append(value, *n),
            Self::Multiply(n) => value * n,
            Self::Divide(n) => value / n,
            Self::Replace(from, to) => replace(value, *from, *to),
            Self::Octal => octal(value),
            Self::Backspace => value / 10,
        }
    }
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inner = s
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
            .ok_or_else(|| format!("missing brackets: {s:?}"))?;

        let num = |text: &str| {
            text.parse::<Value>()
                .map_err(|e| format!("bad number {text:?} in {s:?}: {e}"))
        };

        if let Some(rest) = inner.strip_prefix('*') {
            return Ok(Self::Multiply(num(rest)?));
        }

        if let Some(rest) = inner.strip_prefix('/') {
            return Ok(Self::Divide(num(rest)?));
        }

        if let Some((from, to)) = inner.split_once("->") {
            return Ok(Self::Replace(num(from)?, num(to)?));
        }

        match inner {
            "oct" => Ok(Self::Octal),
            "bksp" => Ok(Self::Backspace),
            _ => Ok(Self::Append(num(inner)?)),
        }
    }
}

fn reachable(
    buttons: &[Button],
    max_presses: usize,
    allowed: impl Fn(Value) -> bool,
) -> HashSet<Value> {
    let mut seen = HashSet::from([0]);
    let mut values = HashSet::from([0]);

    for _ in 0..max_presses {
        let mut next = HashSet::new();

        for &value in &values {
            for button in buttons {
                let result = button.apply(value);

                if allowed(result) && seen.insert(result) {
                    next.insert(result);
                }
            }
        }

        if next.is_empty() {
            break;
        }
        values = next;
    }

    seen
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()
        .unwrap()
}

fn part1(input: &str) -> Value {
    let buttons = parse_buttons(input);
    reachable(&buttons, 3, |_| true).iter().sum()
}

fn part2(input: &str) -> Value {
    let buttons = parse_buttons(input);
    reachable(&buttons, usize::MAX, |v| v <= MAX_DISPLAY)
        .iter()
        .sum()
}

fn main() {
    let input = include_str!("input.txt").trim();
    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }
}
