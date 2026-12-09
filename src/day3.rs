use aoc2026::Day;

#[derive(Debug)]
pub struct Day3 {
    cells: Vec<Cell>,
    width: usize,
    height: usize,
    trees: Vec<(usize, usize)>,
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

        let mut trees = vec![];
        cells.iter().enumerate().for_each(|(i, cell)| {
            let x = i % width;
            let y = i / width;

            if let Cell::SmokeTrees = cell {
                trees.push((x, y));
            }
        });

        Self {
            cells,
            width,
            height,
            trees,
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
        dbg!(self.permute());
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

    fn permute(&self) -> usize {
        let mut count = 0;

        for (a, &(ax, ay)) in self.trees.iter().enumerate() {
            let bs = a + 1;
            eprintln!("outer loop");

            for (b, &(bx, by)) in self.trees[bs..].iter().enumerate() {
                let bi = bs + b;
                let cs = bi + 1;

                for (c, &(cx, cy)) in self.trees[cs..].iter().enumerate() {
                    let ci = cs + c;
                    let ds = ci + 1;

                    for &(dx, dy) in self.trees[ds..].iter() {
                        // let di = ds + d;

                        let sidea = (ax.abs_diff(bx) as f32).hypot(ay.abs_diff(by) as f32);
                        let sideb = (ax.abs_diff(cx) as f32).hypot(ay.abs_diff(cy) as f32);
                        let sidec = (bx.abs_diff(dx) as f32).hypot(by.abs_diff(dy) as f32);
                        let sided = (cx.abs_diff(dx) as f32).hypot(cy.abs_diff(dy) as f32);

                        let diaga = (ax.abs_diff(dx) as f32).hypot(ay.abs_diff(dy) as f32);
                        let diagb = (bx.abs_diff(cx) as f32).hypot(by.abs_diff(cy) as f32);

                        if sidea == sideb && sidea == sidec && sidea == sided && diaga == diagb {
                            // eprintln!("{sidea} {sideb} {sidec} {sided}");
                            // eprintln!(
                            //     "{a:?} {bi:?} {ci:?} {di:?}",
                            //     a = (a % self.width, a / self.width),
                            //     bi = (bi % self.width, bi / self.width),
                            //     ci = (ci % self.width, ci / self.width),
                            //     di = (di % self.width, di / self.width)
                            // );
                            // eprintln!();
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

    #[test]
    fn examples_p2() {
        assert_eq!(
            Day3::from_text(
                "....#..
.......
#......
.......
......#
.......
..#....",
            )
            .permute(),
            1,
        );
        assert_eq!(
            Day3::from_text(
                "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
            )
            .permute(),
            6,
        );
        assert_eq!(
            Day3::from_text(
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
            )
            .permute(),
            6,
        );
        assert_eq!(
            Day3::from_text(
                "#.###
.##.#
##.##
.#.#.
.##.#",
            )
            .permute(),
            5,
        );
        assert_eq!(
            Day3::from_text(
                "#######
#######
#######
#######
#######
#######
#######",
            )
            .permute(),
            196,
        );
    }

    #[test]
    fn example_bad() {
        assert_eq!(
            Day3::from_text(
                "#.###
.##.#
##.##
.#.#.
.##.#",
            )
            .permute(),
            5,
        );
    }
}
