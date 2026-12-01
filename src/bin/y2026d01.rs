use advent_of_code::Day;
use advent_of_code::day::run_day;
use std::collections::HashMap;

pub struct Day01;

impl Day for Day01 {
    const YEAR: i32 = 2026;
    const DAY: i32 = 1;

    fn solve_part1(&self, input: &str) -> String {
        let lines: Vec<i32> = input.lines().map(|x| x.parse().unwrap() ).collect();
        let mut freq = HashMap::new();

        for line in lines {
            let single_freq = freq.entry(line).or_insert(0);
            *single_freq += 1;
        }

        let mut values_list: Vec<(&i32, &i32)> = freq.iter().collect();
        values_list.sort_unstable_by_key(|(_, count_a)| *count_a);

        let prod: i64 = values_list.iter().rev().take(3).map(|(k, _)| **k as i64).product();

        prod.to_string()
    }

    fn solve_part2(&self, input: &str) -> String {
        let lines: Vec<i32> = input.lines().map(|x| x.parse().unwrap() ).collect();
        let mut freq = HashMap::new();

        for line in lines {
            let single_freq = freq.entry(line).or_insert(0);
            *single_freq += 1;
        }

        let mut values_list: Vec<(&i32, &i32)> = freq.iter().collect();
        values_list.sort_unstable_by_key(|(_, count_a)| *count_a);

        let prod: i64 = values_list.iter().take(3).map(|(k, _)| **k as i64).product();

        prod.to_string()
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
    fn solve_part1(#[files("test_data/test_expec/y2026_d01_*.1out")] out_path: PathBuf) {
        test_part_runner(&Day01, Day01::solve_part1, &out_path).expect("Incorrect result");
    }

    #[rstest]
    fn solve_part2(#[files("test_data/test_expec/y2026_d01_*.2out")] out_path: PathBuf) {
        test_part_runner(&Day01, Day01::solve_part2, &out_path).expect("Incorrect result");
    }
}