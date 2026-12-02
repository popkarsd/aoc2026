use std::{collections::HashMap};

fn _calc_dist(input: &str) -> i32{
    let mut ans = 0;
    let mut lcind: i32 = 0;   
    let colors = "roygbv";
    for c in input.chars(){
        let ind: i32 = colors.find(c).unwrap() as i32;
        let mut dist = (ind - lcind + 6) % 6;
        if dist == 0{
            dist = 6;
        }
        ans += dist;
        lcind = ind;
    }
    ans
}

pub fn _solve_1(input: &str) -> i32 {
    _calc_dist(input)
}

pub fn _solve_2(input: &str) -> i32 {
    let mut string_vec: Vec<char> = input.chars().collect();
    let order = HashMap::from([
        ('r', 1),
        ('v', 2),
        ('b', 3),
        ('g', 4),
        ('y', 5),
        ('o', 6),
    ]);
    string_vec.sort_by_key(|c| order.get(c).copied().unwrap());
    let transformed_input: String = string_vec.into_iter().collect();
    _calc_dist(&transformed_input)
}