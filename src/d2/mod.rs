use std::{cmp::Reverse, collections::HashMap};

const fn sequence(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!(),
    }
}

pub fn p1(input: &str) -> i32 {
    let mut result = 0;
    let mut last_value = 0;

    for char in input.trim().chars() {
        let value = sequence(char);
        result += value - last_value + ((value - last_value) <= 0) as i32 * 6;
        last_value = value;
    }

    result
}

pub fn p2(input: &str) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use crate::d2::{p1, p2};

    #[test]
    fn p1_test() {
        let input = include_str!("d2_test.txt");
        assert_eq!(p1(input), 16)
    }

    #[test]
    fn p2_test() {
        let input = include_str!("d2_test.txt");
        assert_eq!(p2(input), 193050)
    }
}
