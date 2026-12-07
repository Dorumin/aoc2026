pub trait Day {
    fn from_text(text: &str) -> Self;

    fn part1(&self);

    fn part2(&self);
}
