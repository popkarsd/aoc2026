use std::{collections::HashMap};

pub fn _select_top3_prod(input: &str, larger: bool) -> i32 {
    let mut counts = HashMap::new();

    for line in input.lines() {
        let number: i32 = line.parse().unwrap();
        let count = counts.entry(number).or_insert(0);
        *count += 1;
    }

    let mut vec_counts: Vec<(i32, i32)> = Vec::new();
    for (number, count) in &counts {
        vec_counts.push((*count, *number));
    }
    if larger{
        vec_counts.sort_by(|a, b| b.cmp(a));
    } else {
        vec_counts.sort();
    }
    
    return vec_counts[0].1 * vec_counts[1].1 * vec_counts[2].1;
}


pub fn _solve_1(input: &str) -> i32 { 
    _select_top3_prod(input, true)
}

pub fn _solve_2(input: &str) -> i32 {
    _select_top3_prod(input, false)
}