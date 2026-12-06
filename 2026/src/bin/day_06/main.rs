use std::collections::{HashMap, HashSet, VecDeque};

type Coordinates = (i64, i64);
type Orientation = fn(i64, i64) -> Coordinates;

fn parse_graph(input: &str) -> HashMap<&str, HashSet<&str>> {
    let mut graph: HashMap<&str, HashSet<&str>> = HashMap::new();

    for line in input.lines() {
        let (key, values) = line.split_once('-').unwrap();
        let values = values.split(',');

        for value in values {
            graph.entry(key).or_default().insert(value);
            graph.entry(value).or_default().insert(key);
        }
    }

    graph
}

fn part1(input: &str) -> &str {
    let mut graph = parse_graph(input);

    while graph.len() > 1 {
        let layer: Vec<&str> = graph
            .iter()
            .filter(|(_, neighbours)| neighbours.len() < 4)
            .map(|(&node, _)| node)
            .collect();

        for node in layer {
            if let Some(neighbours) = graph.remove(node) {
                for neighbour in neighbours {
                    if let Some(set) = graph.get_mut(neighbour) {
                        set.remove(node);
                    }
                }
            }
        }
    }

    graph.into_keys().next().unwrap()
}

fn distances<'a>(
    graph: &HashMap<&'a str, HashSet<&'a str>>,
    start: &'a str,
) -> HashMap<&'a str, usize> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);

    while let Some(node) = queue.pop_front() {
        for &neighbour in &graph[node] {
            if !dist.contains_key(neighbour) {
                dist.insert(neighbour, dist[node] + 1);
                queue.push_back(neighbour);
            }
        }
    }

    dist
}

fn part2(input: &str, anchors: [(&str, Coordinates); 3], target: &str) -> Coordinates {
    let graph = parse_graph(input);
    let n = graph.len().isqrt();
    let mut locations: HashMap<&str, (i64, i64)> = HashMap::new();

    let corners: Vec<&str> = graph
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .map(|(&node, _)| node)
        .collect();

    let a = corners[0];
    let dist_a = distances(&graph, a);

    let b = corners
        .iter()
        .copied()
        .find(|&corner| dist_a[corner] == n - 1)
        .unwrap();
    let dist_b = distances(&graph, b);

    for &node in graph.keys() {
        let row = (dist_a[node] + dist_b[node] - (n - 1)) / 2;
        let col = (dist_a[node] + (n - 1) - dist_b[node]) / 2;
        locations.insert(node, (row as i64, col as i64));
    }

    let orientations: [Orientation; 8] = [
        |r, c| (c, r),
        |r, c| (-c, r),
        |r, c| (c, -r),
        |r, c| (-c, -r),
        |r, c| (r, c),
        |r, c| (-r, c),
        |r, c| (r, -c),
        |r, c| (-r, -c),
    ];

    let (key, real) = anchors[0];
    let (row, col) = locations[key];

    for orientation in orientations {
        let (x, y) = orientation(row, col);
        let offset = (real.0 - x, real.1 - y);

        let place = |node| {
            let (row, col) = locations[node];
            let (x, y) = orientation(row, col);

            (x + offset.0, y + offset.1)
        };

        if anchors.iter().all(|&(key, real)| place(key) == real) {
            return place(target);
        }
    }
    unreachable!("one orientation must fit the anchors")
}

fn main() {
    let input = include_str!("input.txt").trim();
    println!("Part 1: {}", part1(input));
    let (x, y) = part2(
        input,
        [("1", (47, 30)), ("2", (29, 59)), ("3", (56, 35))],
        "2026",
    );
    println!("Part 2: {x},{y}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "6");
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            part2(
                EXAMPLE,
                [("1", (11, 20)), ("2", (10, 22)), ("3", (12, 20))],
                "7"
            ),
            (12, 22)
        )
    }
}
