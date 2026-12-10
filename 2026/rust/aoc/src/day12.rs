//! <https://adventofcode.com/2026/day/12>

#[must_use]
pub fn part_one(_input: &str) -> u64 {
    todo!()
}

#[must_use]
pub fn part_two(_input: &str) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use crate::input::{example, real};

    const DAY: u8 = 12;

    #[test]
    fn part_one() {
        assert_eq!(super::part_one(&example(DAY, None)), 0);
        assert_eq!(super::part_one(&real(DAY)), 0);
    }

    #[test]
    fn part_two() {
        assert_eq!(super::part_two(&example(DAY, None)), 0);
        assert_eq!(super::part_two(&real(DAY)), 0);
    }
}
