use std::fs;

// mod day1;
mod day2;


fn main() {
    let contents = fs::read_to_string("inp/day2.in").expect("Should have been able to read the file");
    let ans = day2::_solve_2(&contents);
    println!("Answer: {ans}");
}
