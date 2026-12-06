mod part1;
mod part2;

use std::fs;

fn main() {
    let contents = fs::read_to_string("./input").unwrap();

    part1::run(&contents);
    part2::run(&contents);
}
