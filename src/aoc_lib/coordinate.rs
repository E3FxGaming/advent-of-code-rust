use std::error::Error;
use std::ops::Add;

#[derive(Debug)]
pub enum CoordinateError {
    ConversionError { msg: String, original: Box<dyn Error> },
    AdditionError { msg: String, original: Box<dyn Error> }
}

#[derive(Clone)]
pub struct Coordinate {
    pub row: usize,
    pub col: usize
}

pub trait CoordDiff {
    fn row_diff(&self, other: &Coordinate) -> i64;
    fn col_diff(&self, other: &Coordinate) -> i64;
}

impl Copy for Coordinate {
    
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