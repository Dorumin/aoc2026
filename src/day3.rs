use aoc2026::Day;

#[derive(Debug)]
pub struct Day3 {
    cells: Vec<Cell>,
    width: usize,
    height: usize,
}

#[derive(Debug, Clone)]
enum Cell {
    Empty,
    SmokeTrees,
}

impl Cell {
    fn from_char(c: char) -> Self {
        match c {
            '.' => Cell::Empty,
            '#' => Cell::SmokeTrees,
            _ => unreachable!(),
        }
    }
}

impl Day for Day3 {
    fn from_text(text: &str) -> Self {
        let mut cells = vec![];
        let mut width = 0;
        let mut height = 0;

        for line in text.lines() {
            width = line.len();
            height += 1;

            cells.extend(line.chars().map(Cell::from_char));
        }

        Self {
            cells,
            width,
            height,
        }
    }

    fn part1(&mut self) {
        dbg!(self.at(0, 0));
        dbg!(self.at(0, 1));
        dbg!(self.at(12, 0));
        dbg!(self.at(0, 28));

        dbg!(self.count_incfs());
    }

    fn part2(&mut self) {
        todo!()
    }
}

impl Day3 {
    fn at(&self, x: usize, y: usize) -> Cell {
        self.cells[y * self.width + x].clone()
    }

    fn count_incfs(&self) -> usize {
        let mut count = 0;

        for x in 0..self.width {
            for y in 0..self.height {
                if let Cell::SmokeTrees = self.at(x, y) {
                    for distance in 1.. {
                        let dx = x + distance;
                        let dy = y + distance;

                        if dx >= self.width || dy >= self.height {
                            break;
                        }

                        let others = [(dx, y), (x, dy), (dx, dy)];

                        if others
                            .iter()
                            .all(|(ox, oy)| matches!(self.at(*ox, *oy), Cell::SmokeTrees))
                        {
                            count += 1;
                        }
                    }
                }
            }
        }

        count
    }
}

#[cfg(test)]
mod tests {
    use aoc2026::Day;

    use crate::day3::Day3;

    #[test]
    fn examples() {
        assert_eq!(
            Day3::from_text(
                "#..#
.##.
.##.
#..#",
            )
            .count_incfs(),
            2,
        );
        assert_eq!(
            Day3::from_text(
                "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
            )
            .count_incfs(),
            2,
        );
        assert_eq!(
            Day3::from_text(
                "#.#.#
.....
#.#.#
.....
#.#.#",
            )
            .count_incfs(),
            5,
        );
        assert_eq!(
            Day3::from_text(
                "#####
#####
#####
#####
#####",
            )
            .count_incfs(),
            30,
        );
    }
}
