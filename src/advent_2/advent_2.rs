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

pub fn solve_advent_2(advent: &Advent2) -> u64 {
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
    let string_value: String = number.to_string();

    is_multi_substrings(&string_value)
}

fn is_multi_substrings(value: &str) -> bool {
    let len = value.len();
    let max_window_size = value.len() / 2;

    for window_size in 1..=max_window_size {
        if !len.is_multiple_of(window_size) {
            continue;
        }

        let repeats = len / window_size;

        let expected = value[0..window_size].repeat(repeats);
        if expected == value {
            return true;
        }
    }

    false
}

#[cfg(test)]
mod test {
    use crate::advent_2::advent_2::{Advent2, is_multi_substrings, solve_advent_2};

    #[test]
    fn test() {
        let path = "/Users/akhtyamovrr/dev/advent2025/src/advent_2/test";
        let advent = Advent2::new(path);

        let actual = solve_advent_2(&advent);
        assert_eq!(4174379265, actual);
    }

    #[test]
    fn test_multi_substrings() {
        assert!(is_multi_substrings("22"));
        assert!(is_multi_substrings("1111111"));
        assert!(is_multi_substrings("123123123"));
    }
}
