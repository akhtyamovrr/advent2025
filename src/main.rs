use crate::advent_2::advent_2::{Advent2, solve_advent_2};

mod advent_1;
mod advent_2;

fn main() {
    let advent_2 = Advent2::new("/Users/akhtyamovrr/dev/advent2025/src/advent_2/input");
    println!("{}", solve_advent_2(&advent_2));
}
