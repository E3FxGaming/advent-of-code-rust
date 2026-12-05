use advent_of_code::test_setup::{update_all, update_latest};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    //update_all(None, false)
    update_latest()
}