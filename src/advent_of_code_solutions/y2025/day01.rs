use crate::advent_of_code_lib::Day;

pub struct Day01;

impl Day for  Day01 {
    fn solve_part1(&self, input: &String) -> String {
        let lines = input.lines();
        let mut position = 50;
        let mut position_at_zero_count = 0;

        for line in lines {
            let direction = &line[0..1];
            let amount_str = &line[1..];
            let amount: i32 = amount_str.parse().unwrap();

            let op_modifier = if direction == "R" { 1 } else { - 1 };
            let amount_mod = amount * op_modifier;
            position += amount_mod;
            if position < 0 {
                position += 100;
            }
            position = position.abs() % 100;
            if position == 0 {
                position_at_zero_count += 1;
            }
        }

        position_at_zero_count.to_string()
    }

    fn solve_part2(&self, input: &String) -> String {
        println!("{}", input);
        todo!()
    }
}

#[cfg(test)]
mod test {
    use std::fs;
    use std::path::PathBuf;
    use rstest::rstest;
    use crate::advent_of_code_lib::Day;
    use crate::advent_of_code_solutions::y2025::day01::Day01;

    #[rstest]
    fn solve_part1(#[files("test_data/y2025/Day01/part1_*.in")] input_path: PathBuf) {
        let input = fs::read_to_string(&input_path).unwrap();
        let expected = fs::read_to_string(input_path.with_extension("out")).unwrap();
        let day: Day01 = Day01;
        let actual = day.solve_part1(&input);
        assert_eq!(expected, actual);
    }
}
