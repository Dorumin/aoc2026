use std::collections::HashSet;

use aoc2026::Day;
use itertools::Itertools;

#[derive(Debug, Clone, PartialEq)]
pub struct Day5 {
    state: i64,
    buttons: Vec<Button>,
}

#[derive(Debug, Clone, PartialEq)]
enum Button {
    Append(i64),
    Mul(i64),
    Div(i64),
    Replace(i64, i64),
    Octal,
    Backspace,
}

impl Button {
    fn from_brackets(s: &str) -> Option<Self> {
        let inner = s.trim().strip_prefix("[")?.strip_suffix("]")?;

        if let Some(rest) = inner.strip_prefix("*") {
            Some(Button::Mul(rest.parse().ok()?))
        } else if let Some(rest) = inner.strip_prefix("/") {
            Some(Button::Div(rest.parse().ok()?))
        } else if inner.contains("->") {
            let mut split = inner.split("->");
            let (a, b) = (split.next()?, split.next()?);

            Some(Button::Replace(a.parse().ok()?, b.parse().ok()?))
        } else if inner == "oct" {
            Some(Button::Octal)
        } else if inner == "bksp" {
            Some(Button::Backspace)
        } else {
            Some(Button::Append(inner.parse().ok()?))
        }
    }

    fn apply(&self, mut state: i64) -> i64 {
        // precond: all numbers but `state` are single-digit
        match self {
            Button::Append(n) => state * 10 + n,
            Button::Mul(n) => state * n,
            Button::Div(n) => state / n,
            Button::Replace(a, b) => {
                let mut scratch = 0;
                let mut mul = 1;

                loop {
                    let digit = state % 10;
                    state /= 10;

                    if digit == *a {
                        scratch += b * mul;
                    } else {
                        scratch += digit * mul;
                    }

                    mul *= 10;

                    // Must be at the end of loop {} and not in while for Replace(0, 8).apply(0)
                    if state == 0 {
                        break;
                    }
                }

                scratch
            }
            Button::Octal => {
                // thanks gemini
                let mut octal = 0;
                let mut place = 1;

                while state > 0 {
                    let remainder = state % 8;
                    octal += remainder * place;
                    state /= 8;
                    place *= 10;
                }

                octal
            }
            Button::Backspace => state / 10,
        }
    }
}

impl Day5 {
    fn proliferate(&self, depth: i64) -> impl Iterator<Item = i64> {
        (0..depth)
            .map(|_| self.buttons.iter())
            .multi_cartesian_product()
            .map(|ops| {
                // eprintln!("{ops:?}");

                ops.iter().fold(self.state, |n, button| button.apply(n))
            })
    }

    fn pontificate(&self, max_v: i64) -> HashSet<i64> {
        let mut states = HashSet::from([self.state]);

        loop {
            let start_len = states.len();

            for state in states.iter().cloned().collect::<Vec<_>>() {
                for button in self.buttons.iter() {
                    let next = button.apply(state);

                    if next > max_v {
                        continue;
                    }

                    states.insert(next);
                }
            }

            if states.len() == start_len {
                break;
            }
        }

        states
    }
}

impl Day for Day5 {
    fn from_text(text: &str) -> Self {
        Self {
            state: 0,
            buttons: text
                .split(" ")
                .map(Button::from_brackets)
                .map(Option::unwrap)
                .collect(),
        }
    }

    fn part1(&mut self) {
        dbg!(
            self.proliferate(3)
                .collect::<HashSet<_>>()
                .iter()
                .sum::<i64>()
        );
    }

    fn part2(&mut self) {
        dbg!(self.pontificate(9999).iter().sum::<i64>());
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use aoc2026::Day;

    use crate::day5::{Button, Day5};

    #[test]
    fn parses() {
        let day = Day5::from_text("[bksp] [9] [2] [*5] [oct] [1->9] [0->3] [*9] [/2]");

        assert_eq!(
            day,
            Day5 {
                state: 0,
                buttons: vec![
                    Button::Backspace,
                    Button::Append(9),
                    Button::Append(2),
                    Button::Mul(5),
                    Button::Octal,
                    Button::Replace(1, 9),
                    Button::Replace(0, 3),
                    Button::Mul(9),
                    Button::Div(2)
                ]
            }
        );
    }

    #[test]
    fn buttons() {
        assert_eq!(Button::Append(3).apply(0), 3);
        assert_eq!(Button::Append(3).apply(3), 33);
        assert_eq!(Button::Mul(11).apply(0), 0);
        assert_eq!(Button::Mul(11).apply(123), 1353);
        assert_eq!(Button::Div(7).apply(118), 16);
        assert_eq!(Button::Div(7).apply(16), 2);
        assert_eq!(Button::Replace(1, 8).apply(101), 808);
        assert_eq!(Button::Replace(0, 8).apply(0), 8);
        assert_eq!(Button::Octal.apply(123), 173);
        assert_eq!(Button::Octal.apply(173), 255);
        assert_eq!(Button::Backspace.apply(26), 2);
        assert_eq!(Button::Backspace.apply(2), 0);
    }

    #[test]
    fn example() {
        let day = Day5::from_text("[9] [*9] [/2] [1->9] [oct] [bksp]");
        let results: HashSet<_> = day.proliferate(3).collect();

        assert_eq!(results.iter().sum::<i64>(), 4268);
        assert_eq!(results.len(), 22)
    }

    #[test]
    fn example_part2() {
        let day = Day5::from_text("[9] [*9] [/2] [1->9] [oct] [bksp]");
        let results = day.pontificate(9999);

        assert_eq!(results.iter().sum::<i64>(), 35332647);
        assert_eq!(results.len(), 8040);
    }
}
