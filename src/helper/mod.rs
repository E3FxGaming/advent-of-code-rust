use std::{fs, io};
use std::path::PathBuf;
use crate::Day;
use crate::helper::HelperError::OutputFileNotReadError;

#[derive(Debug)]
pub enum HelperError {
    FindSepError,
    OutputFileNotReadError(io::Error)
}

pub fn string_before_last<'a>(input: &'a str, sep: &str) -> Result<&'a str, HelperError> {
    let last_index = input.rfind(sep).ok_or(HelperError::FindSepError)?;
    Ok(&input[0.. last_index])
}

pub fn test_part_runner<D: Day>(day: &D, part: fn(&D, &str) -> String, out_path: &PathBuf) -> Result<(), HelperError> {
    let expected = fs::read_to_string(out_path).map_err(OutputFileNotReadError)?;
    
    let input_file_path = out_path.with_extension("in");
    let input = fs::read_to_string(&input_file_path).unwrap();

    println!("Input: {}", input_file_path.as_os_str().to_str().unwrap());
    println!("Output: {}", out_path.as_os_str().to_str().unwrap());
    let actual = part(day, &input);
    assert_eq!(expected, actual);
    Ok(())
}