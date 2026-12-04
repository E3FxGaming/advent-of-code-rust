use advent_of_code::Day;
use advent_of_code::day::run_day;

pub struct Day04;


fn check_possible(input: &str, pattern_len: usize) -> bool {
    let mut pattern: Vec<Option<char>> = vec![None; pattern_len];
    for (index, c) in input.chars().enumerate() {
        if c == '?' { continue }
        let pattern_index = index % pattern_len;
        if let Some(existing_c) = pattern[pattern_index] {
            if existing_c != c { return false }
        } else { pattern[pattern_index] = Some(c) }
    }

    true
}

fn solve_barcode(input: &str) -> usize {
    let mut test_len = 1usize;
    while !check_possible(input, test_len) {
        test_len += 1;
    }

    test_len
}


impl Day for Day04 {
    const YEAR: i32 = 2026;
    const DAY: i32 = 4;

    fn solve_part1(&self, input: &str) -> String {
        input.lines().map(solve_barcode).sum::<usize>().to_string()
    }

    fn solve_part2(&self, input: &str) -> String {
        let new_inp: String = input.chars().filter(|c|!c.is_whitespace()).collect();
        let pattern_len = solve_barcode(new_inp.as_str());
        pattern_len.to_string()
    }
}

fn main() {
    run_day(Day04);
}

#[cfg(test)]
mod test {
    use super::Day04;
    use advent_of_code::Day;
    use advent_of_code::helper::test_part_runner;
    use rstest::rstest;
    use std::path::PathBuf;

    #[rstest]
    fn solve_part1(#[files("test_data/test_expec/y2026_d04_*.1out")] out_path: PathBuf) {
        test_part_runner(&Day04, Day04::solve_part1, &out_path).expect("Incorrect result");
    }

    #[rstest]
    fn solve_part2(#[files("test_data/test_expec/y2026_d04_*.2out")] out_path: PathBuf) {
        test_part_runner(&Day04, Day04::solve_part2, &out_path).expect("Incorrect result");
    }
}
