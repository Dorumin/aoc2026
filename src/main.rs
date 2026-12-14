use aoc2026::Day;
use include_dir::{Dir, include_dir};

static PROJECT_DIR: Dir<'_> = include_dir!("inputs");

mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;

fn main() {
    let day: u32 = std::env::args()
        .nth(1)
        .expect("pass a day number")
        .parse()
        .expect("day is a number");
    let part: u32 = std::env::args()
        .nth(2)
        .expect("pass a part number")
        .parse()
        .expect("part is a number");

    let file_contents_text = String::from_utf8(
        PROJECT_DIR
            .get_file(format!("day{day}.txt"))
            .unwrap()
            .contents()
            .to_owned(),
    )
    .expect("day inputs are utf-8 strings");

    let day: &mut dyn Day = match day {
        1 => &mut day1::Day1::from_text(&file_contents_text),
        2 => &mut day2::Day2::from_text(&file_contents_text),
        3 => &mut day3::Day3::from_text(&file_contents_text),
        4 => &mut day4::Day4::from_text(&file_contents_text),
        5 => &mut day5::Day5::from_text(&file_contents_text),
        6 => &mut day6::Day6::from_text(&file_contents_text),
        _ => panic!("No matching day implemented"),
    };

    match part {
        1 => day.part1(),
        2 => day.part2(),
        _ => panic!("Let's not get overeager"),
    }
}
