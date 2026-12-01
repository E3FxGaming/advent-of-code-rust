use advent_of_code::Day;
use advent_of_code::day::run_day;

pub struct Day01;

fn translate_actionable(line: &str) -> i32 {
    let direction = &line[0..1];
    let amount_str = &line[1..];
    let amount: i32 = amount_str.parse().unwrap();

    let op_modifier = if direction == "R" { 1 } else { - 1 };
    amount * op_modifier
}

impl Day for Day01 {
    const YEAR: i32 = 2025;
    const DAY: i32 = 1;

    fn solve_part1(&self, input: &str) -> String {
        let lines = input.lines();
        let mut position = 50;
        let mut position_at_zero_count = 0;

        for line in lines {
            let action = translate_actionable(line) % 100;
            position += action;
            position %= 100;
            if position < 0 {
                position += 100;
            }
            if position == 0 {
                position_at_zero_count += 1;
            }
        }

        position_at_zero_count.to_string()
    }

    fn solve_part2(&self, input: &str) -> String {
        let lines = input.lines();
        let mut current_position = 50;
        let mut zero_count = 0;

        for line in lines {
            let action = translate_actionable(line);
            let next_position = current_position + action;
            if current_position > 0 && next_position <= 0 {
                zero_count += 1;
            }
            zero_count += next_position.abs() / 100;

            current_position = next_position % 100;
            if current_position < 0 {
                current_position += 100;
            }
        }

        zero_count.to_string()
    }
}

fn main() {
    run_day(Day01);
}

#[cfg(test)]
mod test {
    use super::Day01;
    use advent_of_code::Day;
    use advent_of_code::helper::test_part_runner;
    use rstest::rstest;
    use std::path::PathBuf;

    #[rstest]
    fn solve_part1(#[files("test_data/test_expec/y2025_d01_*.1out")] out_path: PathBuf) {
        test_part_runner(&Day01, Day01::solve_part1, &out_path).expect("Incorrect result");
    }

    #[rstest]
    fn solve_part2(#[files("test_data/test_expec/y2025_d01_*.2out")] out_path: PathBuf) {
        test_part_runner(&Day01, Day01::solve_part2, &out_path).expect("Incorrect result");
    }
}

