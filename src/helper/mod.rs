use crate::Day;
use crate::helper::HelperError::{InputFileNotReadError, OutputFileNotReadError};
use std::path::PathBuf;
use std::{fs, io};

#[derive(Debug)]
pub enum HelperError {
    FindSeparatorError,
    OutputFileNotReadError(io::Error),
    InputFileNotReadError(io::Error)
}

pub fn string_before_last<'a>(input: &'a str, sep: &str) -> Result<&'a str, HelperError> {
    let last_index = input.rfind(sep).ok_or(HelperError::FindSeparatorError)?;
    Ok(&input[0..last_index])
}

pub fn test_part_runner<D: Day>(
    day: &D,
    part: fn(&D, &str) -> String,
    out_path: &PathBuf,
) -> Result<(), HelperError> {
    let expected = fs::read_to_string(out_path)
        .map(|x| x.trim().to_string())
        .map_err(OutputFileNotReadError)?;

    let input_file_path = out_path.with_extension("in");
    let input = fs::read_to_string(&input_file_path)
        .map(|txt| txt.trim().to_string())
        .map_err(InputFileNotReadError)?;

    println!("Input: {}", input_file_path.display());
    println!("Output: {}", out_path.display());
    let actual = part(day, &input);
    assert_eq!(expected, actual);
    Ok(())
}
