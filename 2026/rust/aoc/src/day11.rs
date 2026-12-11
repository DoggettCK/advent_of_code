//! <https://adventofcode.com/2026/day/11>

#[derive(Debug, Copy, Clone)]
enum Comparator {
    GreaterThan(i64),
    LessThan(i64),
}

#[derive(Debug, Copy, Clone)]
enum Command {
    Add(i64),
    Subtract(i64),
    ConditionalAdd(i64, Comparator),
    ConditionalSubtract(i64, Comparator),
}

fn parse(input: &str) -> Vec<Command> {
    let mut commands = vec![];

    for line in input.lines() {
        let command: Command = match line.split_once(" if acc ") {
            Some((op, cond)) => {
                let comparator: Comparator;

                if let Some(conditional) = cond.strip_prefix("> ") {
                    comparator = Comparator::GreaterThan(conditional.parse().unwrap());
                } else if let Some(conditional) = cond.strip_prefix("< ") {
                    comparator = Comparator::LessThan(conditional.parse().unwrap());
                } else {
                    panic!("invalid comparison statement")
                }

                if let Some(value) = op.strip_prefix("acc = acc + ") {
                    Command::ConditionalAdd(value.parse().unwrap(), comparator)
                } else if let Some(value) = op
                    .strip_prefix("acc = ")
                    .and_then(|r| r.strip_suffix(" - acc"))
                {
                    Command::ConditionalSubtract(value.parse().unwrap(), comparator)
                } else {
                    panic!("invalid command: {op}");
                }
            }
            _ => {
                if let Some(value) = line.strip_prefix("acc = acc + ") {
                    Command::Add(value.parse().unwrap())
                } else if let Some(value) = line
                    .strip_prefix("acc = ")
                    .and_then(|r| r.strip_suffix(" - acc"))
                {
                    Command::Subtract(value.parse().unwrap())
                } else {
                    panic!("invalid command: {line}");
                }
            }
        };
        commands.push(command);
    }

    commands
}

#[must_use]
pub fn part_one(input: &str) -> i64 {
    let commands = parse(input);
    let mut acc = 2_026;

    for command in commands {
        match command {
            Command::Add(val) => acc += val,
            Command::Subtract(val) => acc = val - acc,
            Command::ConditionalAdd(val, comparator) => match comparator {
                Comparator::GreaterThan(gt_val) if acc > gt_val => acc += val,
                Comparator::LessThan(lt_val) if acc < lt_val => acc += val,
                _ => {}
            },
            Command::ConditionalSubtract(val, comparator) => match comparator {
                Comparator::GreaterThan(gt_val) if acc > gt_val => acc = val - acc,
                Comparator::LessThan(lt_val) if acc < lt_val => acc = val - acc,
                _ => {}
            },
        }
    }

    acc
}

#[must_use]
pub fn part_two(_input: &str) -> i64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use crate::input::{example, real};

    const DAY: u8 = 11;

    #[test]
    fn part_one() {
        assert_eq!(super::part_one(&example(DAY, None)), 3_545);
        assert_eq!(super::part_one(&real(DAY)), 6_239_292);
    }

    #[test]
    fn part_two() {
        assert_eq!(super::part_two(&example(DAY, None)), 0);
        assert_eq!(super::part_two(&real(DAY)), 0);
    }
}
