use std::{cmp::Reverse, collections::HashMap, result};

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

/// 1.  First count occurences of each instruction
/// 2.  Collect into a vector of (instruction, occurences) and order each element by its instruction's distance compared to the previous one.
///     The first instruction is compared to 'r'.
/// 3.  Loop and add to the result :
///     1. The distance of the instruction from the previous one
///     2. (occurences - 1) * 6 to count the number of times we go to the next same instruction
pub fn p2(input: &str) -> i32 {
    let mut occurences = HashMap::new();
    for c in input.trim().chars() {
        *occurences.entry(c).or_insert(0) += 1;
    }

    let mut ordered: Vec<(&char, &i32)> = occurences.iter().collect::<Vec<_>>();
    for i in 0..ordered.len() {
        let mut prev;
        if i == 0 {
            prev = sequence('r');
        } else {
            prev = sequence(*ordered[i - 1].0);
        }

        let best = (i..ordered.len())
            .max_by_key(|&j| {
                let value = sequence(*ordered[j].0);
                value - prev + ((value - prev) <= 0) as i32 * 6
            })
            .unwrap();

        ordered.swap(i, best);
    }

    let mut result = 0;
    for (i, (char, occurence)) in ordered.iter().enumerate() {

        let mut last_value;
        if i == 0 {
            last_value = sequence('r');
        } else {
            last_value = sequence(*ordered[i-1].0);
        }
        let value = sequence(**char);
        result += value - last_value + ((value - last_value) <= 0) as i32 * 6;
        result += (*occurence - 1) * 6;
    }
    result
}

#[cfg(test)]
mod tests {
    use crate::d2::{p1, p2};

    #[test]
    fn p1_test() {
        let input = include_str!("d2_p1_1_test.txt");
        assert_eq!(p1(input), 16);
        let input = include_str!("d2_p1_2_test.txt");
        assert_eq!(p1(input), 11);
    }

    #[test]
    fn p2_test() {
        let input = include_str!("d2_p2_1_test.txt");
        assert_eq!(p2(input), 32);
        let input = include_str!("d2_p2_2_test.txt");
        assert_eq!(p2(input), 33);
    }
}
