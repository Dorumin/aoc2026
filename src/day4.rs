use std::collections::{HashMap, HashSet};

use itertools::Itertools;

use crate::Day;

pub struct Day4 {
    barcodes: Vec<Barcode>,
}

#[derive(Debug, Clone, PartialEq)]
struct Barcode {
    codes: Vec<Color>,
}

impl Barcode {
    fn from_line(line: &str) -> Self {
        Self {
            codes: line.chars().map(Color::from_char).collect(),
        }
    }

    fn to_line(&self) -> String {
        self.codes.iter().map(|code| code.to_char()).collect()
    }

    fn from_colors(colors: Vec<Color>) -> Self {
        Self { codes: colors }
    }

    fn solve(&self) -> Option<(Barcode, Barcode)> {
        for len in 0..self.codes.len() {
            eprintln!("{len:?}");

            for combination in (0..=len)
                .map(|_| Color::CONCRETE_COLORS.iter().cloned())
                .multi_cartesian_product()
            {
                let potential = Barcode::from_colors(combination);

                if let Some(solution) = potential.fill_other(self) {
                    return Some((potential, solution));
                }
            }
        }

        None
    }

    fn fill_other(&self, other: &Barcode) -> Option<Barcode> {
        let mut filled = other.clone();

        for (i, other) in other.codes.iter().enumerate() {
            let replacement = &self.codes[i % self.codes.len()];

            if *other == Color::Unimportant {
                filled.codes[i] = replacement.clone();
            } else if other != replacement {
                eprintln!(
                    "bailing out: {other:?} {replacement:?} {i} {}",
                    i % self.codes.len()
                );

                return None;
            }
        }

        Some(filled)
    }

    fn solve_but_not_fucking_stupid(&self) -> Option<(Barcode, Barcode)> {
        let mut requirements = HashMap::new();

        for (index, color) in self.codes.iter().enumerate() {
            if color.is_concrete() {
                requirements.insert(index, color.clone());
            }
        }

        for len_index in 0..self.codes.len() {
            let len = len_index + 1;
            let mut buckets: HashMap<usize, HashSet<_>> = HashMap::new();

            for (index, required) in requirements.iter() {
                buckets.entry(index % len).or_default().insert(required);
            }

            if !buckets.values().all(|bucket| bucket.len() <= 1) {
                eprintln!("impossible with len {len}");
                continue;
            }

            eprintln!("trying with len {len}");

            let mod_requirements: HashMap<_, _> = buckets
                .into_iter()
                .map(|(k, v)| (k, v.into_iter().next().cloned().unwrap()))
                .collect();

            fn recurse(
                index: usize,
                target_len: usize,
                complete_len: usize,
                requirements: &HashMap<usize, Color>,
                mod_requirements: &HashMap<usize, Color>,
                current: &mut Vec<Color>,
            ) -> bool {
                if index == target_len {
                    return true;
                }

                if let Some(required) = mod_requirements.get(&index) {
                    current.push(required.clone());

                    let found = recurse(
                        index + 1,
                        target_len,
                        complete_len,
                        requirements,
                        mod_requirements,
                        current,
                    );

                    if !found {
                        current.pop();
                    }

                    return found;
                }

                'outer: for color in Color::CONCRETE_COLORS {
                    for i in (index..complete_len).step_by(target_len) {
                        eprintln!("guessing {index} {complete_len} {target_len} {color:?} {i}");

                        if let Some(required) = requirements.get(&i)
                            && *required != color
                        {
                            eprintln!("doesnt match requirement");

                            continue 'outer;
                        }
                    }

                    current.push(color.clone());

                    if recurse(
                        index + 1,
                        target_len,
                        complete_len,
                        requirements,
                        mod_requirements,
                        current,
                    ) {
                        return true;
                    }

                    current.pop();
                }

                false
            }

            let mut buffer = Vec::new();

            if recurse(
                0,
                len,
                self.codes.len(),
                &requirements,
                &mod_requirements,
                &mut buffer,
            ) {
                println!("Found: {:?}", buffer);

                let barcode = Barcode::from_colors(buffer);
                eprintln!("{}", barcode.to_line());

                let filled = barcode.fill_other(self).unwrap();

                eprintln!("{}", filled.to_line());

                return Some((barcode, filled));
            }
        }

        todo!();
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unimportant,
}

impl Color {
    const CONCRETE_COLORS: [Color; 6] = [
        Color::Red,
        Color::Orange,
        Color::Yellow,
        Color::Green,
        Color::Blue,
        Color::Violet,
    ];

    fn is_concrete(&self) -> bool {
        !matches!(self, Color::Unimportant)
    }

    fn from_char(c: char) -> Self {
        match c {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            '?' => Color::Unimportant,
            _ => unreachable!(),
        }
    }

    fn to_char(&self) -> char {
        match self {
            Color::Red => 'r',
            Color::Orange => 'o',
            Color::Yellow => 'y',
            Color::Green => 'g',
            Color::Blue => 'b',
            Color::Violet => 'v',
            Color::Unimportant => '?',
        }
    }
}

impl Day for Day4 {
    fn from_text(text: &str) -> Self {
        Self {
            barcodes: text.lines().map(Barcode::from_line).collect(),
        }
    }

    fn part1(&mut self) {
        let mut total = 0;

        for line in self.barcodes.iter() {
            eprintln!("{line:?}");

            let (potential, _solution) = line.solve().unwrap();

            total += potential.codes.len();
        }

        dbg!(total);
    }

    fn part2(&mut self) {
        let ultramegabarcode = self.collapse_into_ultramegabarcode();

        let (potential, _solution) = ultramegabarcode.solve_but_not_fucking_stupid().unwrap();

        dbg!(potential.codes.len());
    }
}

impl Day4 {
    fn collapse_into_ultramegabarcode(&mut self) -> Barcode {
        let mut ultramegabarcode = Barcode::from_colors(vec![]);

        for code in std::mem::take(&mut self.barcodes) {
            ultramegabarcode.codes.extend(code.codes);
        }

        ultramegabarcode
    }
}

#[cfg(test)]
mod tests {
    use aoc2026::Day;

    use crate::day4::{Barcode, Day4};

    #[test]
    fn examples() {
        assert_eq!(
            Barcode::from_line("rgbrgbrgbr").solve(),
            Some((Barcode::from_line("rgb"), Barcode::from_line("rgbrgbrgbr")))
        );
        assert_eq!(
            Barcode::from_line("?rv").solve(),
            Some((Barcode::from_line("vr"), Barcode::from_line("vrv")))
        );
        assert_eq!(
            Barcode::from_line("o??v???y").solve(),
            Some((Barcode::from_line("oryvr"), Barcode::from_line("oryvrory")))
        );
        assert_eq!(
            Barcode::from_line("??b?????").solve(),
            Some((Barcode::from_line("b"), Barcode::from_line("bbbbbbbb")))
        );
    }

    #[test]
    fn examples2() {
        let barcode = Day4::from_text(
            "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r",
        )
        .collapse_into_ultramegabarcode();

        assert_eq!(
            barcode.solve_but_not_fucking_stupid(),
            Some((
                Barcode::from_line("rrovbrgogryyrvro"),
                Barcode::from_line(
                    "rrovbrgogryyrvrorrovbrgogryyrvrorrovbrgogryyrvrorrovbrgogryyrvrorrovbr"
                )
            ))
        );
    }
}
