use crate::{
    advent_1::advent_1::{Advent1, solve},
    advent_2::advent_2::{Advent2, solve_advent_2},
};

mod advent_1;
mod advent_2;

fn main() {
    // let advent_1 = Advent1::new("/Users/akhtyamovrr/dev/advent2025/src/advent_1/input");
    // println!("Advent1: {}", solve(&advent_1));

    let advent_2 = Advent2::new("/Users/akhtyamovrr/dev/advent2025/src/advent_2/input");
    println!("{}", solve_advent_2(&advent_2));
}

// use std::rc::Rc;
// use std::cell::RefCell;

// #[derive(Debug)]
// struct Node {
//     value: i32,
//     prev: Option<Rc<RefCell<Node>>>,
//     next: Option<Rc<RefCell<Node>>>,
// }

// impl Node {
//     fn new(value: i32) -> Rc<RefCell<Self>> {
//         Rc::new(RefCell::new(Self {
//             value,
//             prev: None,
//             next: None,
//         }))
//     }
// }

// fn create_circular_list() -> Option<Rc<RefCell<Node>>> {
//     let mut head: Option<Rc<RefCell<Node>>> = None;
//     let mut prev: Option<Rc<RefCell<Node>>> = None;

//     for i in 0..100 {
//         let node = Node::new(i);

//         if let Some(p) = prev {
//             p.borrow_mut().next = Some(node.clone());
//             node.borrow_mut().prev = Some(p);
//         } else {
//             head = Some(node.clone());
//         }
//         prev = Some(node);
//     }

//     // Close the circle
//     if let (Some(h), Some(last)) = (head.as_ref(), prev.as_ref()) {
//         last.borrow_mut().next = Some(h.clone());
//         h.borrow_mut().prev = Some(last.clone());
//     }

//     head
// }

// // Print helpers
// fn print_forward(start: &Rc<RefCell<Node>>, count: usize) {
//     let mut curr = Some(start.clone());
//     print!("Forward : ");
//     for _ in 0..count {
//         if let Some(n) = curr {
//             print!("{} ", n.borrow().value);
//             curr = n.borrow().next.clone();
//         }
//     }
//     println!("... (circular)");
// }

// fn print_backward(start: &Rc<RefCell<Node>>, count: usize) {
//     let mut curr = Some(start.clone());
//     print!("Backward: ");
//     for _ in 0..count {
//         if let Some(n) = curr {
//             print!("{} ", n.borrow().value);
//             curr = n.borrow().prev.clone();
//         }
//     }
//     println!("... (circular)");
// }

// fn main() {
//     let head = create_circular_list().expect("List is not empty");

//     println!("Circular doubly-linked list with 0..99 created!\n");

//     print_forward(&head, 15);
//     print_backward(&head, 15);

//     // Safely move 50 steps forward without holding a borrow
//     let mut current = head.clone();
//     for _ in 0..50 {
//         // Extract the next pointer *without* keeping a borrow open
//         let next = current.borrow().next.as_ref().unwrap().clone();
//         current = next;
//     }

//     println!("\n--- Around node 50 ---");
//     print_backward(&current, 6);
//     print!(" <-> {} <-> ", current.borrow().value);
//     // Go one step forward to print after 50
//     let next_after_50 = current.borrow().next.as_ref().unwrap().clone();
//     print_forward(&next_after_50, 6);
// }
