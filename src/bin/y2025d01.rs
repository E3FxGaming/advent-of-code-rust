use std::fs;
use advent_of_code::Day;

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

    fn solve_part1(&self, input: &String) -> String {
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

    fn solve_part2(&self, input: &String) -> String {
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
    fn assert_impl<T: Day>(d: T) {
        let input_path_str = format!(
            "{}/test_data/day_input/y{}_d{:0>2}.txt",
            env!("CARGO_MANIFEST_DIR"),
            T::YEAR,
            T::DAY
        );

        println!("Year {}, day {}, running on: {}", T::YEAR, T::DAY, input_path_str);
        let contents = fs::read_to_string(input_path_str).unwrap();

        println!("Part 1: {}", d.solve_part1(&contents));
        println!("Part 2: {}", d.solve_part2(&contents));
    }
    let day : Day01 = Day01;
    assert_impl(day);
}

#[cfg(test)]
mod test {
    use std::fs;
    use std::path::{PathBuf};
    use rstest::rstest;
    use advent_of_code::Day;
    use super::Day01;

    #[rstest]
    fn solve_part1(#[files("test_data/test_expec/y2025_d01_c*.in")] input_path: PathBuf) {
        let day: Day01 = Day01;

        let input = fs::read_to_string(&input_path).unwrap();

        //part 1
        let p1_outfile_name = format!("{}_1.out", input_path.file_stem().unwrap().display());
        let p1_outfile_path = input_path.parent().unwrap().join(&p1_outfile_name);

        if p1_outfile_path.exists() {
            println!("Part 1 out file name: {}", p1_outfile_path.as_os_str().to_str().unwrap());
            let expected = fs::read_to_string(p1_outfile_path).unwrap();
            let actual = day.solve_part1(&input);
            assert_eq!(expected, actual);
        } else {
            println!("Part 1 out file doesn't exist: {}", p1_outfile_path.as_os_str().to_str().unwrap());
        }
    }

    #[rstest]
    fn solve_part2(#[files("test_data/test_expec/y2025_d01_c*.in")] input_path: PathBuf) {
        let day: Day01 = Day01;

        let input = fs::read_to_string(&input_path).unwrap();

        //part 2
        let p2_outfile_name = format!("{}_2.out", input_path.file_stem().unwrap().display());
        let p2_outfile_path = input_path.parent().unwrap().join(&p2_outfile_name);

        if p2_outfile_path.exists() {
            println!("Part 2 out file name: {}", p2_outfile_path.as_os_str().to_str().unwrap());
            let expected = fs::read_to_string(p2_outfile_path).unwrap();
            let actual = day.solve_part2(&input);
            assert_eq!(expected, actual);
        } else {
            println!("Part 2 out file doesn't exist: {}", p2_outfile_path.as_os_str().to_str().unwrap());
        }
    }
}

