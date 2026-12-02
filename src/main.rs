use std::env;
use std::fs;

mod day1;


fn main() {
    // println!("Hello, world!");
    let contents = fs::read_to_string("inp/day1.in").expect("Should have been able to read the file");
    let ans = day1::solve(&contents);
    println!("Answer: {ans}");
    // println!("With text:\n{contents}");
}
