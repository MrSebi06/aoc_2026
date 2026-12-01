use std::{cmp::Reverse, collections::HashMap};

pub fn p1(input: &str) -> usize {
    let mut nums: HashMap<&str, i32> = HashMap::new();

    for line in input.lines() {
        if !nums.contains_key(line) {
            nums.insert(line, 0);
        }
        *nums.get_mut(line).unwrap() += 1;
    }

    let mut sorted = nums.iter().collect::<Vec<(_)>>();
    sorted.sort_by_key(|k| Reverse(k.1));
    return sorted[..3]
        .iter()
        .map(|x| x.0.parse::<usize>().unwrap())
        .product();
}

pub fn p2(input: &str) -> usize {
    let mut nums: HashMap<&str, i32> = HashMap::new();

    for line in input.lines() {
        if !nums.contains_key(line) {
            nums.insert(line, 0);
        }
        *nums.get_mut(line).unwrap() += 1;
    }

    let mut sorted = nums.iter().collect::<Vec<(_)>>();
    sorted.sort_by_key(|k| k.1);
    return sorted[..3]
        .iter()
        .map(|x| x.0.parse::<usize>().unwrap())
        .product();
}

#[cfg(test)]
mod tests {
    use crate::d1::{p1, p2};

    #[test]
    fn p1_test() {
        let input = include_str!("d1_test.txt");
        assert_eq!(p1(input), 186276)
    }

    #[test]
    fn p2_test() {
        let input = include_str!("d1_test.txt");
        assert_eq!(p2(input), 193050)
    }
}
