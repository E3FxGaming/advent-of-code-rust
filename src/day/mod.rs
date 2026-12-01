pub trait Day {
    const YEAR: i32;
    const DAY: i32;

    fn solve_part1(&self, input: &String) -> String;
    fn solve_part2(&self, input: &String) -> String;
}