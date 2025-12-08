use std::{
    fs::File,
    io::{BufRead, BufReader},
};

pub struct Advent2 {
    file_name: String,
}

impl Advent2 {
    pub fn new(file_name: &str) -> Self {
        Advent2 {
            file_name: String::from(file_name),
        }
    }
}

#[derive(Debug)]
struct Range {
    from: u64,
    to: u64,
}

pub fn solve_1(advent: &Advent2) -> u64 {
    let ranges = parse_ranges(&advent.file_name);

    let mut result = 0;

    for range in ranges {
        for number in range.from..=range.to {
            if is_generated(number) {
                result += number;
            }
        }
    }

    result
}

fn parse_ranges(file_name: &str) -> Vec<Range> {
    let mut ranges: Vec<Range> = Vec::new();

    let file = File::open(file_name).unwrap();
    let reader = BufReader::new(file);

    for line_res in reader.lines() {
        let line = line_res.unwrap();

        let string_ranges = line.split(",");

        for single_range in string_ranges {
            let split: Vec<&str> = single_range.split("-").collect();

            let range = Range {
                from: split[0].parse().unwrap(),
                to: split[1].parse().unwrap(),
            };

            ranges.push(range);
        }
    }

    ranges
}

fn is_generated(number: u64) -> bool {
    let string_value = number.to_string();
    let len = string_value.len();

    if len < 2 || len % 2 == 1 {
        return false;
    }

    let middle = len / 2;

    if string_value[0..middle] == string_value[middle..len] {
        return true;
    }
    false
}

#[cfg(test)]
mod test {
    use crate::advent_2::advent_2::{Advent2, solve_1};

    #[test]
    fn test() {
        let path = "/Users/akhtyamovrr/dev/advent2025/src/advent_2/test";
        let advent = Advent2::new(path);

        let actual = solve_1(&advent);
        assert_eq!(1227775554, actual);
    }
}
