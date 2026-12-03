use advent_of_code::Day;
use advent_of_code::day::run_day;

pub struct Day03;

impl Day for Day03 {
    const YEAR: i32 = 2026;
    const DAY: i32 = 3;

    fn solve_part1(&self, input: &str) -> String {
        todo!();
    }

    fn solve_part2(&self, input: &str) -> String {
        todo!();
    }
}

fn main() {
    run_day(Day03);
}

#[cfg(test)]
mod test {
    use super::Day03;
    use advent_of_code::Day;
    use advent_of_code::helper::test_part_runner;
    use rstest::rstest;
    use std::path::PathBuf;

    #[rstest]
    fn solve_part1(#[files("test_data/test_expec/y2026_d03_*.1out")] out_path: PathBuf) {
        test_part_runner(&Day03, Day03::solve_part1, &out_path).expect("Incorrect result");
    }

    #[rstest]
    fn solve_part2(#[files("test_data/test_expec/y2026_d03_*.2out")] out_path: PathBuf) {
        test_part_runner(&Day03, Day03::solve_part2, &out_path).expect("Incorrect result");
    }
}