use aoc2026::Day;
use include_dir::{Dir, include_dir};

static PROJECT_DIR: Dir<'_> = include_dir!("inputs");

mod day1;

fn main() {
    let day: u32 = std::env::args()
        .nth(1)
        .expect("day number")
        .parse()
        .expect("day is a number");
    let part: u32 = std::env::args()
        .nth(2)
        .expect("part number")
        .parse()
        .expect("part is a number");

    let file_contents_text = String::from_utf8(
        PROJECT_DIR
            .get_file("day1.txt")
            .unwrap()
            .contents()
            .to_owned(),
    )
    .expect("day inputs are utf-8 strings");

    match (day, part) {
        (1, 1) => day1::Day1::from_text(&file_contents_text).part1(),
        (1, 2) => day1::Day1::from_text(&file_contents_text).part2(),
        _ => panic!("No matching day implemented"),
    }
}
