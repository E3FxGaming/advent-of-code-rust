use advent_of_code::Day;
use advent_of_code::aoc_lib::coordinate::{CoordDiff, Coordinate};
use advent_of_code::day::run_day;
use std::collections::HashSet;

pub struct Day03;

fn sparse_row(input: &[u8]) -> Vec<usize> {
    let result: Vec<usize> = input
        .iter()
        .enumerate()
        .filter_map(|(col_i, e)| if *e == b'#' { Some(col_i) } else { None })
        .collect();
    result
}

impl Day for Day03 {
    const YEAR: i32 = 2026;
    const DAY: i32 = 3;

    fn solve_part1(&self, input: &str) -> String {
        let input_num: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
        let row_indices = 0usize..input_num.len();

        let mut result: i64 = 0;
        for (top_row_i, top_row) in input_num.iter().enumerate() {
            let sparse_top_row = sparse_row(top_row);

            //search for squares
            for (l_i, top_left) in sparse_top_row.iter().enumerate() {
                for top_right in &sparse_top_row[l_i + 1..] {
                    let side_length = top_right - top_left;
                    let bottom_row_i = top_row_i + side_length;
                    if row_indices.contains(&bottom_row_i)
                        && input_num[bottom_row_i][*top_left] == b'#'
                        && input_num[bottom_row_i][*top_right] == b'#'
                    {
                        result += 1;
                    }
                }
            }
        }

        result.to_string()
    }

    fn solve_part2(&self, input: &str) -> String {
        let mut tree_registry: Vec<Coordinate> = vec![];
        let mut enumerated_field: Vec<Vec<Option<usize>>> = vec![];
        for (row_i, row) in input.lines().enumerate() {
            let mut enumerated_row: Vec<Option<usize>> = vec![];
            for (col_i, c) in row.as_bytes().iter().enumerate() {
                if *c == b'#' {
                    let coordinate = Coordinate {
                        row: row_i,
                        col: col_i,
                    };
                    enumerated_row.push(Some(tree_registry.len()));
                    tree_registry.push(coordinate);
                } else {
                    enumerated_row.push(None);
                }
            }
            enumerated_field.push(enumerated_row);
        }
        let row_indices = 0usize..enumerated_field.len();
        let col_indices = 0usize..enumerated_field[0].len();

        fn theoretical_squares(start_points: &(Coordinate, Coordinate)) -> Vec<[Coordinate; 2]> {
            let row_diff = start_points.0.row_diff(&start_points.1);
            let col_diff = start_points.0.col_diff(&start_points.1);

            let mut result: Vec<[Coordinate; 2]> = vec![];

            let a_res = &start_points.1 + (-col_diff, row_diff);
            if let Ok(a) = a_res {
                let b_res = &start_points.0 + (-col_diff, row_diff);
                if let Ok(b) = b_res {
                    let square: [Coordinate; 2] = [a, b];
                    result.push(square);
                }
            }

            result
        }

        let coord_to_id = |coordinate: Coordinate| -> Option<usize> {
            if row_indices.contains(&coordinate.row) && col_indices.contains(&coordinate.col) {
                enumerated_field[coordinate.row][coordinate.col]
            } else {
                None
            }
        };

        let mut squares: HashSet<[usize; 4]> = HashSet::new();

        for first_id in 0..tree_registry.len() {
            let first_coord = &tree_registry[first_id];
            for second_id in (first_id + 1)..tree_registry.len() {
                let second_coord = &tree_registry[second_id];
                let potential_squares = theoretical_squares(&(*first_coord, *second_coord));
                for potential_square in potential_squares {
                    let third_coord_res = coord_to_id(potential_square[0]);
                    if let Some(third_id) = third_coord_res {
                        let fourth_id_res = coord_to_id(potential_square[1]);
                        if let Some(fourth_id) = fourth_id_res {
                            let mut square = [first_id, second_id, third_id, fourth_id];
                            square.sort();
                            squares.insert(square);
                        }
                    }
                }
            }
        }

        squares.len().to_string()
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
