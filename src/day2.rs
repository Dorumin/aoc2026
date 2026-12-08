use aoc2026::Day;

#[derive(Debug)]
pub struct Day2 {
    waypoints: Vec<Waypoint>,
    position: Waypoint,
    distance_walked: u32,
}

#[derive(Debug, PartialEq)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    fn from_char(c: char) -> Self {
        match c {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => unreachable!("nuh uh x{c}x"),
        }
    }

    fn next(&self) -> Self {
        match self {
            Waypoint::Red => Waypoint::Orange,
            Waypoint::Orange => Waypoint::Yellow,
            Waypoint::Yellow => Waypoint::Green,
            Waypoint::Green => Waypoint::Blue,
            Waypoint::Blue => Waypoint::Violet,
            Waypoint::Violet => Waypoint::Red,
        }
    }
}

impl Day for Day2 {
    fn from_text(text: &str) -> Self {
        Self {
            waypoints: text
                .chars()
                .filter(|c| !char::is_ascii_whitespace(c))
                .map(Waypoint::from_char)
                .collect(),
            position: Waypoint::Red,
            distance_walked: 0,
        }
    }

    fn part1(&mut self) {
        self.walk();

        dbg!(self.distance_walked);
    }

    fn part2(&mut self) {
        todo!()
    }
}

impl Day2 {
    fn walk(&mut self) {
        for next_waypoint in self.waypoints.iter() {
            loop {
                self.position = self.position.next();
                self.distance_walked += 1;

                if self.position == *next_waypoint {
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use aoc2026::Day;

    use crate::day2::{self, Waypoint};

    #[test]
    fn test1() {
        let mut day = day2::Day2::from_text("obbvb");

        day.walk();

        assert_eq!(day.position, Waypoint::Blue);
        assert_eq!(day.distance_walked, 16);
    }
}
