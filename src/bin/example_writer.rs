use std::fs;
use std::path::PathBuf;
use std::str::FromStr;
use serde::Deserialize;

#[derive(Deserialize)]
struct Config {
    year: i32,
    day: i32,
    case: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    input: String,
    part1_exp: Option<String>,
    part2_exp: Option<String>
}

fn main() {
    let single_file_name = "y2026d03.toml";

    let root_path = env!("CARGO_MANIFEST_DIR");
    let mut test_data_path = PathBuf::from_str(root_path).unwrap();
    test_data_path.push("test_data");
    assert!(test_data_path.is_dir(), "test_data dir not found");

    let toml_data_path = test_data_path.join("toml_data");
    assert!(toml_data_path.is_dir(), "toml_data dir not found");

    let toml_file_path = toml_data_path.join(single_file_name);
    assert!(toml_file_path.is_file(), "single_file not found");

    let file_content = fs::read_to_string(toml_file_path).unwrap();

    let config: Config = toml::from_str(file_content.as_str()).unwrap();

    let filename_base = format!("y{}_d{:0>2}_", config.year, config.day);

    let test_expec_path = test_data_path.join("test_expec");
    assert!(test_expec_path.is_dir(), "test_epxec dir not found");

    let case_output = |out_file_name: &str, content: &str| {
        let full_path = test_expec_path.join(out_file_name);
        fs::write(full_path, content.trim())
            .unwrap_or_else(|_| panic!("Failed to write out to {}", out_file_name));
    };

    for (i, case) in config.case.iter().enumerate() {
        let case_plus = i + 1;
        // input
        {
            let full_file_name = format!("{}c{}.in", filename_base, case_plus);
            let full_path = test_expec_path.join(&full_file_name);
            fs::write(full_path, case.input.trim())
                .unwrap_or_else(|_| panic!("Failed to write .in to {}", full_file_name.as_str()));
        }
        //part 1
        if let Some(expected1) = &(case.part1_exp) {
            case_output(
                format!("{}c{}.1out", filename_base, case_plus).as_str(),
                expected1.as_str()
            )
        }

        //part 2
        if let Some(expected2) = &(case.part2_exp) {
            case_output(
                format!("{}c{}.2out", filename_base, case_plus).as_str(),
                expected2.as_str()
            )
        }
    }
}