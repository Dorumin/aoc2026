pub trait Day {
    fn from_text(text: &str) -> Self
    where
        Self: Sized;

    fn part1(&mut self);

    fn part2(&mut self);
}
