use std::fs;

pub trait Day {
    const YEAR: i32;
    const DAY: i32;

    fn solve_part1(&self, input: &str) -> String;
    fn solve_part2(&self, input: &str) -> String;
}

pub fn run_day<T: Day>(day: T) {
    let input_path_str = format!(
        "{}/test_data/day_input/y{}_d{:0>2}.txt",
        env!("CARGO_MANIFEST_DIR"),
        T::YEAR,
        T::DAY
    );

    println!("Year {}, day {}, running on: {}", T::YEAR, T::DAY, input_path_str);
    let contents = fs::read_to_string(input_path_str).unwrap().trim().to_string();

    println!("Part 1: {}", day.solve_part1(&contents));
    println!("Part 2: {}", day.solve_part2(&contents));
}