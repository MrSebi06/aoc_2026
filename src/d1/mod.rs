pub fn p1(input: &str) -> usize {
    0
}

pub fn p2(input: &str) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use crate::d1::{p1, p2};

    #[test]
    fn p1_test() {
        let input = include_str!("d1_test.txt");
        assert_eq!(p1(input), 0)
    }

    #[test]
    fn p2_test() {
        let input = include_str!("d1_test.txt");
        assert_eq!(p2(input), 0)
    }
}
