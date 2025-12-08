use std::cell::RefCell;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::rc::Rc;

pub struct Advent1 {
    file_name: String,
}

#[derive(Debug)]
struct Node {
    value: i32,
    prev: Option<Rc<RefCell<Node>>>,
    next: Option<Rc<RefCell<Node>>>,
}

impl Node {
    fn new(value: i32) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self {
            value,
            prev: None,
            next: None,
        }))
    }
}

impl Advent1 {
    pub fn new(file_name: &str) -> Self {
        Advent1 {
            file_name: String::from(file_name),
        }
    }
}

pub fn solve(advent: &Advent1) -> i32 {
    // create list
    let head = create_circular_list().expect("List is not empty");
    // initial node
    let mut current_node = head.clone();

    for _ in 0..50 {
        // Extract the next pointer *without* keeping a borrow open
        let next = current_node.borrow().next.as_ref().unwrap().clone();
        current_node = next;
    }

    let val = current_node.borrow().value;
    println!("Initial point: {}", val);
    
    // read input file
    let file = File::open(advent.file_name.clone()).unwrap();
    let reader = BufReader::new(file);

    let mut password = 0;
    for line_result in reader.lines() {
        // Handle potential errors for each line
        let line = line_result.unwrap();

        // let current_diff = parse_line(&line) % 100;
        // current += current_diff;
        // current = if current < 0 {
        //     100 + current
        // } else {
        //     current % 100
        // };
        // // println!("{}", current);
        // if current == 0 {
        //     password += 1;
        // }
        let mut crossings = 0;
        (current_node, crossings) = process_line(&line, current_node);
        password += crossings;
    }

    password
}

fn parse_line(line: &str) -> i32 {
    let direction = line.chars().next().unwrap();
    // L - minus, R - plus
    let multiplier = if direction == 'L' {
        -1
    } else if direction == 'R' {
        1
    } else {
        panic!("unexpected")
    };

    let value: i32 = line[1..].parse().expect("Failed to parse string as i32");

    multiplier * value
}

fn process_line(line: &str, mut node: Rc<RefCell<Node>>) -> (Rc<RefCell<Node>>, i32) {
    let direction = line.chars().next().unwrap();
    // L - minus, R - plus
    let direction = if direction == 'L' {
        Direction::Back
    } else if direction == 'R' {
        Direction::Forward
    } else {
        panic!("unexpected")
    };

    let steps: i32 = line[1..].parse().expect("Failed to parse string as i32");

    let mut zero_cross_counter = 0;

    for _ in 0..steps {
        node = match direction {
            Direction::Forward => {
                // Borrow only long enough to read `next`, then drop it immediately
                node.borrow().next.as_ref().unwrap().clone()
            }
            Direction::Back => {
                node.borrow().prev.as_ref().unwrap().clone()
            }
        };

        if node.borrow().value == 0 {
            zero_cross_counter += 1;
        }
    }

    (node, zero_cross_counter)

    
}

enum Direction {
    Forward,
    Back,
}

fn create_circular_list() -> Option<Rc<RefCell<Node>>> {
    let mut head: Option<Rc<RefCell<Node>>> = None;
    let mut prev: Option<Rc<RefCell<Node>>> = None;

    for i in 0..100 {
        let node = Node::new(i);

        if let Some(p) = prev {
            p.borrow_mut().next = Some(node.clone());
            node.borrow_mut().prev = Some(p);
        } else {
            head = Some(node.clone());
        }
        prev = Some(node);
    }

    // Close the circle
    if let (Some(h), Some(last)) = (head.as_ref(), prev.as_ref()) {
        last.borrow_mut().next = Some(h.clone());
        h.borrow_mut().prev = Some(last.clone());
    }

    head
}

#[cfg(test)]
mod test {
    use crate::advent_1::advent_1::{Advent1, solve};

    #[test]
    fn test() {
        let input = "/Users/akhtyamovrr/dev/advent2025/src/advent_1/test";
        let advent = Advent1::new(input);
        let result = solve(&advent);
        assert_eq!(6, result)
    }
}
