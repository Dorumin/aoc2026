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

    fn from_colors(colors: Vec<Color>) -> Self {
        Self { codes: colors }
    }

    fn solve(&self) -> Option<(Barcode, Barcode)> {
        for len in 0..self.codes.len() {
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
                return None;
            }
        }

        Some(filled)
    }
}

#[derive(Debug, Clone, PartialEq)]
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
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use crate::day4::Barcode;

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
        // assert_eq!(
        //     Barcode::from_line("??bg?v??").solve(),
        //     Some((Barcode::from_line("bvbg"), Barcode::from_line("bvbgbvbg")))
        // );
        assert_eq!(
            Barcode::from_line("??b?????").solve(),
            Some((Barcode::from_line("b"), Barcode::from_line("bbbbbbbb")))
        );
    }
}
