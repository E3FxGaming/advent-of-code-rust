use advent_of_code::Day;
use advent_of_code::day::run_day;

pub struct Day02;

const fn map_numeric(input: u8) -> u8 {
    match input {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!("Char not recognized")
    }
}

static COST: [[u64; 6]; 6] = [
    [6, 1, 2, 3, 4, 5],
    [5, 6, 1, 2, 3, 4],
    [4, 5, 6, 1, 2, 3],
    [3, 4, 5, 6, 1, 2],
    [2, 3, 4, 5, 6, 1],
    [1, 2, 3, 4, 5, 6],
];

static OPTIMAL: [[usize; 6]; 6] = [
    [0, 5, 4, 3, 2, 1],
    [1, 0, 5, 4, 3, 2],
    [2, 1, 0, 5, 4, 3],
    [3, 2, 1, 0, 5, 4],
    [4, 3, 2, 1, 0, 5],
    [5, 4, 3, 2, 1, 0],
];

impl Day for Day02 {
    const YEAR: i32 = 2026;
    const DAY: i32 = 2;

    fn solve_part1(&self, input: &str) -> String {
        let input_translated: Vec<u8> = input.bytes().map(map_numeric).collect();
        let res: u64 = input_translated.array_windows().map(|a: &[u8;2] | COST[a[0] as usize][a[1] as usize])
            .fold(COST[0][input_translated[0] as usize], |acc, e| acc + e);
        res.to_string()
    }

    fn solve_part2(&self, input: &str) -> String {
        let input_translated: Vec<u8> = input.bytes().map(map_numeric).collect();
        let mut freq: [u64; 6] = [0; 6];
        input_translated.iter().for_each(|e| freq[*e as usize] += 1);

        let mut current_state: usize = 0;
        let mut res: u64 = 0;

        loop {
            let next_state = OPTIMAL[current_state].iter().find(|x| freq[**x] != 0);
            if let Some(next_index) = next_state {
                res += COST[current_state][*next_index]; //transition
                res += (freq[*next_index] - 1) * 6; //same color
                freq[*next_index] = 0; //don't go here anymore
                current_state = *next_index;
            } else { break }
        }

        res.to_string()
    }
}

fn main() {
    run_day(Day02);
}

#[cfg(test)]
mod test {
    use super::Day02;
    use advent_of_code::Day;
    use advent_of_code::helper::test_part_runner;
    use rstest::rstest;
    use std::path::PathBuf;

    #[rstest]
    fn solve_part1(#[files("test_data/test_expec/y2026_d02_*.1out")] out_path: PathBuf) {
        test_part_runner(&Day02, Day02::solve_part1, &out_path).expect("Incorrect result");
    }

    #[rstest]
    fn solve_part2(#[files("test_data/test_expec/y2026_d02_*.2out")] out_path: PathBuf) {
        test_part_runner(&Day02, Day02::solve_part2, &out_path).expect("Incorrect result");
    }
}