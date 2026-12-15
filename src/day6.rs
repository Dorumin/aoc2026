use std::collections::{HashMap, HashSet};

use aoc2026::Day;
use itertools::Itertools;

#[allow(unused)]
#[derive(Debug)]
pub struct Day6 {
    lights: Vec<Light>,
    map: HashMap<u64, HashSet<u64>>,
    grid: bimap::BiHashMap<(u64, u64), u64>,
}

#[derive(Debug)]
struct Light {
    id: u64,
    connections: Vec<u64>,
}

#[derive(Debug)]
enum Direction {
    Right,
    Down,
    Left,
    Up,
}

impl std::fmt::Display for Day6 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut cell_w = self
            .grid
            .right_values()
            .max()
            .unwrap_or(&1)
            .to_string()
            .len();

        if cell_w.is_multiple_of(2) {
            cell_w += 1;
        }

        let max_x = self.grid.left_values().map(|(x, _)| *x).max().unwrap_or(0);
        let max_y = self.grid.left_values().map(|(_, y)| *y).max().unwrap_or(0);

        for y in 0..=max_y {
            let row: Vec<String> = (0..=max_x)
                .map(|x| {
                    self.grid
                        .get_by_left(&(x, y))
                        .map(|id| format!("{id:^cell_w$}"))
                        .unwrap_or_else(|| " ".repeat(cell_w))
                })
                .collect();

            writeln!(f, "{}", row.join("--"))?;

            if y != max_y {
                let total = (max_x as usize + 1) * (cell_w + 2) - 2;
                let mut sep = vec![' '; total];

                for x in 0..=max_x {
                    sep[x as usize * (cell_w + 2) + cell_w / 2] = '|';
                }

                writeln!(f, "{}", sep.iter().collect::<String>())?;
            }
        }

        Ok(())
    }
}

impl Light {
    fn from_line(line: &str) -> Option<Self> {
        fn strand(s: &str, pat: impl FnMut(char) -> bool) -> Option<(&str, &str)> {
            let rest = s.trim_start_matches(pat);
            let stripped = &s[0..(s.len() - rest.len())];

            Some((stripped, rest))
        }

        let (id, rest) = strand(line, |c: char| c.is_numeric())?;
        let id = id.parse().ok()?;
        let mut rest = rest.strip_prefix('-')?;
        let mut connections = vec![];

        loop {
            let (id, rests) = strand(rest, |c: char| c.is_numeric())?;

            rest = rests;
            let id = id.parse().ok()?;

            connections.push(id);

            if rest.is_empty() {
                break;
            }

            rest = rest.strip_prefix(',')?;
        }

        Some(Light { id, connections })
    }
}

impl Day6 {
    fn grid_from_map(map: &HashMap<u64, HashSet<u64>>) -> bimap::BiHashMap<(u64, u64), u64> {
        let corners: Vec<_> = map.iter().filter(|(_, conns)| conns.len() == 2).collect();

        assert_eq!(corners.len(), 4);

        let top_left = corners.iter().min_by_key(|(id, _)| **id).unwrap();
        let node_going_right = top_left.1.iter().min().unwrap();

        let mut grid = bimap::BiHashMap::new();

        grid.insert((0, 0), *top_left.0);
        grid.insert((1, 0), *node_going_right);

        let mut last = *node_going_right;
        let mut pos = (1, 0);
        let mut direction = Direction::Right;

        loop {
            let connections = map.get(&last).unwrap();

            assert!(connections.len() <= 3);

            let next_valid_connections: Vec<_> = connections
                .iter()
                .filter(|conn| map.get(conn).unwrap().len() < 4 && !grid.contains_right(conn))
                .collect();

            if next_valid_connections.is_empty() {
                break;
            }

            let next_valid_connection = next_valid_connections[0];

            let next_direction = if connections.len() == 2 {
                match &direction {
                    Direction::Right => Direction::Down,
                    Direction::Down => Direction::Left,
                    Direction::Left => Direction::Up,
                    Direction::Up => panic!(),
                }
            } else {
                direction
            };

            let next_pos = match next_direction {
                Direction::Right => (pos.0 + 1, pos.1),
                Direction::Down => (pos.0, pos.1 + 1),
                Direction::Left => (pos.0 - 1, pos.1),
                Direction::Up => (pos.0, pos.1 - 1),
            };

            direction = next_direction;
            pos = next_pos;

            grid.insert(next_pos, *next_valid_connection);
            last = *next_valid_connection;
        }

        loop {
            let in_grid_at_start = grid.len();

            for (id, connections) in map.iter() {
                if grid.contains_right(id) {
                    continue;
                }

                let placed: Vec<_> = connections
                    .iter()
                    .filter(|conn| grid.contains_right(conn))
                    .collect();

                if placed.len() < 2 {
                    continue;
                }

                let Some((diag1, diag2)) = placed.iter().permutations(2).find_map(|p| {
                    let p1: &(u64, u64) = grid.get_by_right(p[0]).unwrap();
                    let p2: &(u64, u64) = grid.get_by_right(p[1]).unwrap();

                    (p1.0.abs_diff(p2.0) == 1 && p1.1.abs_diff(p2.1) == 1).then_some((p1, p2))
                }) else {
                    continue;
                };

                let (flip1, flip2) = ((diag1.0, diag2.1), (diag2.0, diag1.1));

                if !grid.contains_left(&flip1) && !grid.contains_left(&flip2) {
                    // panic!("ambiguous");
                    continue;
                }

                if !grid.contains_left(&flip1) {
                    grid.insert(flip1, *id);
                } else if !grid.contains_left(&flip2) {
                    grid.insert(flip2, *id);
                }
            }

            let in_grid_at_end = grid.len();

            eprintln!("{in_grid_at_start} {in_grid_at_end}");

            if in_grid_at_start == in_grid_at_end {
                break;
            }
        }

        grid
    }
}

impl Day for Day6 {
    fn from_text(text: &str) -> Self {
        let lights: Vec<Light> = text
            .lines()
            .map(Light::from_line)
            .map(Option::unwrap)
            .collect();

        let mut map: HashMap<u64, HashSet<u64>> = HashMap::new();

        for light in lights.iter() {
            map.entry(light.id)
                .or_default()
                .extend(light.connections.iter());

            for connection in light.connections.iter() {
                map.entry(*connection).or_default().insert(light.id);
            }
        }

        let grid = Day6::grid_from_map(&map);

        Self { lights, map, grid }
    }

    fn part1(&mut self) {
        eprintln!("{self}");
    }

    fn part2(&mut self) {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use aoc2026::Day;

    use crate::day6::Day6;

    #[test]
    fn examples() {
        let day = Day6::from_text(
            "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
        );

        dbg!(&day.grid);

        println!("{day}");
    }
}
