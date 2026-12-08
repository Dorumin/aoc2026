use std::collections::HashMap;

use aoc2026::Day;

pub struct Day1 {
    numbers: Vec<u32>,
}

impl Day for Day1 {
    fn from_text(text: &str) -> Self {
        Self {
            numbers: text.lines().map(|line| line.parse().unwrap()).collect(),
        }
    }

    fn part1(&mut self) {
        // I considered doing some weird btreemap or binaryheap bullshit here but let's just map and loop
        let mut map = HashMap::new();

        for nom in self.numbers.iter() {
            *map.entry(nom).or_insert(0u32) += 1;
        }

        let sorted = {
            let mut v: Vec<_> = map.into_iter().collect();
            v.sort_by_key(|(_, occurrences)| *occurrences);
            v
        };

        let (_, third_highest_occurrences) = sorted[sorted.len() - 3];
        let top_three: Vec<_> = sorted
            .iter()
            .filter(|(_, times)| *times >= third_highest_occurrences)
            .collect();

        assert_eq!(top_three.len(), 3);

        let result = top_three.iter().fold(1, |result, (id, _)| result * **id);

        dbg!(result);
    }

    fn part2(&mut self) {
        let mut map = HashMap::new();

        for nom in self.numbers.iter() {
            *map.entry(nom).or_insert(0u32) += 1;
        }

        let sorted = {
            let mut v: Vec<_> = map.into_iter().collect();
            v.sort_by_key(|(_, occurrences)| *occurrences);
            v
        };

        let (_, third_lowest_occurrences) = sorted[2];
        let top_three: Vec<_> = sorted
            .iter()
            .filter(|(_, times)| *times <= third_lowest_occurrences)
            .collect();

        assert_eq!(top_three.len(), 3);

        let result = top_three.iter().fold(1, |result, (id, _)| result * **id);

        dbg!(result);
    }
}
