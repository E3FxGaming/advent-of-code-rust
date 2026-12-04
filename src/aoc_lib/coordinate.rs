use std::error::Error;
use std::ops::Add;
use crate::aoc_lib::coordinate::CoordinateError::{AdditionError, ConversionError};

#[derive(Debug)]
pub enum CoordinateError {
    ConversionError { msg: String, original: Box<dyn Error> },
    AdditionError { msg: String, original: Box<dyn Error> }
}

impl PartialEq for CoordinateError {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (ConversionError { msg: a, original: _ }, ConversionError { msg: b, original: _ }) => a == b,
            (AdditionError { msg: a, original: _ }, AdditionError { msg: b, original: _ }) => a == b,
            _ => false
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coordinate {
    pub row: usize,
    pub col: usize
}

pub trait CoordDiff {
    fn row_diff(&self, other: &Coordinate) -> i64;
    fn col_diff(&self, other: &Coordinate) -> i64;

    fn diff(&self, other: &Coordinate) -> (i64, i64);
}

impl CoordDiff for Coordinate {
    fn row_diff(&self, other: &Coordinate) -> i64 {
        let current_row = i64::try_from(self.row).unwrap();
        let other_row = i64::try_from(other.row).unwrap();
        other_row - current_row
    }

    fn col_diff(&self, other: &Coordinate) -> i64 {
        let current_col = i64::try_from(self.col).unwrap();
        let other_col = i64::try_from(other.col).unwrap();
        other_col - current_col
    }

    fn diff(&self, other: &Coordinate) -> (i64, i64) {
        (self.row_diff(other), self.col_diff(other))
    }
}

impl TryFrom<&Coordinate> for (i64, i64) {
    type Error = CoordinateError;

    fn try_from(value: &Coordinate) -> Result<Self, Self::Error> {
        let first = i64::try_from(value.row).map_err(|e| CoordinateError::ConversionError {
            msg: format!("Failed to convert {} into i64", value.row),
            original: Box::from(e)
        })?;
        let second = i64::try_from(value.col).map_err(|e| CoordinateError::ConversionError {
            msg: format!("Failed to convert {} into i64", value.col),
            original: Box::from(e)
        })?;
        Ok((first, second))
    }
}

impl Add<(i64, i64)> for &Coordinate {
    type Output = Result<Coordinate, CoordinateError>;

    fn add(self, rhs: (i64, i64)) -> Self::Output {
        let self_i64: (i64, i64) = self.try_into()?;
        let new_row = self_i64.0 + rhs.0;
        let new_col = self_i64.1 + rhs.1;

        let new_row_usize = usize::try_from(new_row).map_err(|e|
            CoordinateError::AdditionError {
                msg: format!("Resulting {} is not a valid row usize", new_row),
                original: Box::from(e)
            }
        )?;

        let new_col_usize = usize::try_from(new_col).map_err(|e|
            CoordinateError::AdditionError {
                msg: format!("Resulting {} is not a valid col usize", new_row),
                original: Box::from(e)
            }
        )?;

        Ok(Coordinate { row: new_row_usize, col: new_col_usize })
    }
}

#[cfg(test)]
mod test
{
    use std::assert_matches;
    use std::ops::Add;
    use crate::aoc_lib::coordinate::{CoordDiff, Coordinate};
    use crate::aoc_lib::coordinate::CoordinateError::AdditionError;

    #[test]
    fn test_coordinate_diff() {
        let coordinate_a = Coordinate {row: 5, col: 10};
        let coordinate_b = Coordinate {row: 2, col: 20};
        assert_eq!(coordinate_a.row_diff(&coordinate_b), -3);
        assert_eq!(coordinate_a.col_diff(&coordinate_b), 10);
        assert_eq!(coordinate_a.diff(&coordinate_b), (-3, 10));
    }

    #[test]
    fn test_coordinate_add() {
        let coordinate_a = Coordinate { row: 5, col: 10 };
        assert_eq!(coordinate_a.add((5, 20)), Ok(Coordinate { row: 10, col: 30}));
        assert_eq!(coordinate_a.add((-3, 12)), Ok(Coordinate{ row: 2, col: 22}));
        assert_matches!(coordinate_a.add((-20, 5)),Err(AdditionError { msg: _, original: _}));
        assert_matches!(coordinate_a.add((5, -30)),Err(AdditionError { msg: _, original: _}));
        assert_matches!(coordinate_a.add((-25, -30)),Err(AdditionError { msg: _, original: _}));
    }

}