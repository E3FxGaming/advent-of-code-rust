use advent_of_code::Day;
use advent_of_code::day::run_day;
use num_bigint::BigUint;
use num_traits::identities::Zero;
use regex::Regex;
use std::collections::HashSet;

pub struct Day05;

trait CanApply {
    fn apply(&self, input: &BigUint) -> BigUint;
}

struct Multiply {
    factor: BigUint,
}
struct Divide {
    divisor: BigUint,
}
struct Convert {
    from_digit: BigUint,
    to_digit: BigUint,
}

struct Ins {
    digit: BigUint,
}

enum Transform {
    Oct,
    Bksp,
    Mul(Multiply),
    Div(Divide),
    Conv(Convert),
    Ins(Ins),
}

impl CanApply for Transform {
    fn apply(&self, input: &BigUint) -> BigUint {
        match self {
            Transform::Oct => oct_transf(input),
            Transform::Bksp => input / BigUint::from(10u8),
            Transform::Mul(x) => input * &x.factor,
            Transform::Div(x) => input / &x.divisor,
            Transform::Conv(x) => convert(input, x),
            Transform::Ins(x) => input * BigUint::from(10u8) + &x.digit,
        }
    }
}

fn oct_transf(input: &BigUint) -> BigUint {
    let mut input_rem = input.clone();
    let mut result: BigUint = BigUint::zero();
    let mut multiplier = BigUint::from(1u8);
    let ten = BigUint::from(10u8);
    let eight = BigUint::from(8u8);

    while input_rem > BigUint::zero() {
        let remainder = &input_rem % &eight;
        result += remainder * &multiplier;
        multiplier *= &ten;
        input_rem /= &eight;
    }

    result
}

fn convert(input: &BigUint, convert: &Convert) -> BigUint {
    let mut input_rem = input.clone();

    let mut result = BigUint::zero();
    let mut multiplier = BigUint::from(1u8);
    let ten = BigUint::from(10u8);
    loop {
        let extracted = &input_rem % &ten;
        if extracted == convert.from_digit {
            result += &convert.to_digit * &multiplier;
        } else {
            result += &extracted * &multiplier;
        }

        multiplier *= &ten;
        input_rem /= &ten;

        if input_rem == BigUint::zero() {
            break;
        }
    }

    result
}

fn build_instruction_set(input: &str) -> Vec<Transform> {
    let instr_strings: Vec<&str> = input
        .split_whitespace()
        .map(|single_inst| single_inst.strip_circumfix('[', ']').unwrap())
        .collect();

    let mut instructions: Vec<Transform> = vec![];
    let fn_regex =
        Regex::new(r#"^(oct)$|^(bksp)$|^(\*)(\d)$|^(/)(\d)$|^(\d)(->)(\d)$|^(\d)$"#).unwrap();

    for instr_string in instr_strings {
        let captures = fn_regex.captures(instr_string).map(|captures| {
            captures
                .iter()
                .skip(1)
                .flatten()
                .map(|c| c.as_str())
                .collect::<Vec<_>>()
        });

        match captures.as_deref() {
            Some(["oct"]) => instructions.push(Transform::Oct),
            Some(["bksp"]) => instructions.push(Transform::Bksp),
            Some(["*", x]) => instructions.push(Transform::Mul(Multiply {
                factor: BigUint::from(x.parse::<u8>().unwrap()),
            })),
            Some(["/", x]) => instructions.push(Transform::Div(Divide {
                divisor: BigUint::from(x.parse::<u8>().unwrap()),
            })),
            Some([x, "->", y]) => instructions.push(Transform::Conv(Convert {
                from_digit: BigUint::from(x.parse::<u8>().unwrap()),
                to_digit: BigUint::from(y.parse::<u8>().unwrap()),
            })),
            Some([x]) => instructions.push(Transform::Ins(Ins {
                digit: BigUint::from(x.parse::<u8>().unwrap()),
            })),
            _ => panic!("Unknown Command"),
        }
    }

    instructions
}

fn count_digits(input: &BigUint) -> i32 {
    if *input == BigUint::zero() {
        return 1;
    }

    let mut remaining = input.clone();
    let mut digits: i32 = 0;
    let ten = BigUint::from(10u8);
    while remaining > BigUint::zero() {
        remaining /= &ten;
        digits += 1;
    }

    digits
}

impl Day for Day05 {
    const YEAR: i32 = 2026;
    const DAY: i32 = 5;

    fn solve_part1(&self, input: &str) -> String {
        let instructions = build_instruction_set(input);
        let mut possible_results: HashSet<BigUint> = HashSet::new();
        for button1 in &instructions {
            let button1_result = button1.apply(&BigUint::zero());
            possible_results.insert(button1_result.clone());
            for button2 in &instructions {
                let button2_result = button2.apply(&button1_result);
                possible_results.insert(button2_result.clone());
                for button3 in &instructions {
                    let button3_result = button3.apply(&button2_result);
                    possible_results.insert(button3_result.clone());
                }
            }
        }
        possible_results.iter().sum::<BigUint>().to_string()
    }

    fn solve_part2(&self, input: &str) -> String {
        let instructions = build_instruction_set(input);
        let mut possible_results: HashSet<BigUint> = HashSet::new();
        let mut todo_queue: Vec<BigUint> = vec![BigUint::zero()];
        while let Some(x) = todo_queue.pop() {
            if possible_results.contains(&x) {
                continue;
            }
            for instruction in &instructions {
                let button_res = instruction.apply(&x);
                if count_digits(&button_res) <= 4 {
                    todo_queue.push(button_res);
                }
            }
            possible_results.insert(x);
        }

        possible_results.into_iter().sum::<BigUint>().to_string()
    }
}

fn main() {
    run_day(Day05);
}

#[cfg(test)]
mod test {
    use super::{CanApply, Day05, Transform, count_digits, oct_transf};
    use advent_of_code::Day;
    use advent_of_code::helper::test_part_runner;
    use num_bigint::BigUint;
    use num_traits::Zero;
    use rstest::rstest;
    use std::path::PathBuf;

    #[rstest]
    fn solve_part1(#[files("test_data/test_expec/y2026_d05_*.1out")] out_path: PathBuf) {
        test_part_runner(&Day05, Day05::solve_part1, &out_path).expect("Incorrect result");
    }

    #[rstest]
    fn solve_part2(#[files("test_data/test_expec/y2026_d05_*.2out")] out_path: PathBuf) {
        test_part_runner(&Day05, Day05::solve_part2, &out_path).expect("Incorrect result");
    }

    #[test]
    fn test_oct_transf() {
        assert_eq!(BigUint::from(144u32), oct_transf(&BigUint::from(100u32)));
        assert_eq!(BigUint::from(310u32), oct_transf(&BigUint::from(200u32)));
        assert_eq!(BigUint::from(24u32), oct_transf(&BigUint::from(20u32)));
    }

    #[test]
    fn test_transform() {
        let insert = Transform::Ins(super::Ins {
            digit: BigUint::from(3u8),
        });
        assert_eq!(BigUint::from(3u32), insert.apply(&BigUint::zero()));
        assert_eq!(BigUint::from(33u32), insert.apply(&BigUint::from(3u32)));

        let multiply = Transform::Mul(super::Multiply {
            factor: BigUint::from(11u8),
        });
        assert_eq!(BigUint::zero(), multiply.apply(&BigUint::zero()));
        assert_eq!(
            BigUint::from(1353u32),
            multiply.apply(&BigUint::from(123u32))
        );

        let divide = Transform::Div(super::Divide {
            divisor: BigUint::from(7u8),
        });
        assert_eq!(BigUint::from(16u32), divide.apply(&BigUint::from(118u32)));
        assert_eq!(BigUint::from(2u32), divide.apply(&BigUint::from(16u32)));

        let transform1 = Transform::Conv(super::Convert {
            from_digit: BigUint::from(1u8),
            to_digit: BigUint::from(8u8),
        });
        assert_eq!(
            BigUint::from(808u32),
            transform1.apply(&BigUint::from(101u32))
        );

        let transform2 = Transform::Conv(super::Convert {
            from_digit: BigUint::zero(),
            to_digit: BigUint::from(8u8),
        });
        assert_eq!(BigUint::from(8u32), transform2.apply(&BigUint::zero()));

        let oct = Transform::Oct;
        assert_eq!(BigUint::from(173u32), oct.apply(&BigUint::from(123u32)));
        assert_eq!(BigUint::from(255u32), oct.apply(&BigUint::from(173u32)));

        let bksp = Transform::Bksp;
        assert_eq!(BigUint::from(2u32), bksp.apply(&BigUint::from(26u32)));
        assert_eq!(BigUint::zero(), bksp.apply(&BigUint::from(2u32)));
        assert_eq!(BigUint::zero(), bksp.apply(&BigUint::zero()));
    }

    #[test]
    fn test_count_digits() {
        assert_eq!(4, count_digits(&BigUint::from(1234u32)));
        assert_eq!(4, count_digits(&BigUint::from(9999u32)));
        assert_eq!(4, count_digits(&BigUint::from(1000u32)));
        assert_eq!(1, count_digits(&BigUint::from(0u32)));
        assert_eq!(6, count_digits(&BigUint::from(600000u32)));
        assert_eq!(7, count_digits(&BigUint::from(6000000u32)));
    }
}
