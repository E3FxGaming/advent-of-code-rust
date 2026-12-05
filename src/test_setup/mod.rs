use serde::Deserialize;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

#[derive(Deserialize)]
pub struct Config {
    year: i32,
    day: i32,
    case: Vec<Case>,
}

#[derive(Deserialize)]
pub struct Case {
    input: String,
    part1_exp: Option<String>,
    part2_exp: Option<String>
}

fn all_toml_data(toml_paths: &[PathBuf]) -> Result<Vec<Config>, Box<dyn Error>> {
    toml_paths.iter()
        .map(|path| -> Result<Config, Box<dyn Error>> {
            let toml_content = fs::read_to_string(path)
                .map_err(|e| format!("{}: {e}", path.display()))?;
            toml::from_str(&toml_content)
                .map_err(|e| format!("{}, {e}", path.display()).into())
        })
        .collect()
}

fn handle_toml_config(config: &Config, cases_dir_path: &Path, overwrite_existing: bool) {
    let filename_base = format!("y{}_d{:0>2}_", config.year, config.day);

    let case_output = |out_file_name: &str, content: &str| {
        let full_path = cases_dir_path.join(out_file_name);
        if !full_path.exists() || overwrite_existing {
            fs::write(full_path, content.trim())
                .unwrap_or_else(|_| panic!("Failed to write out to {}", out_file_name));
        }
    };

    for (i, case) in config.case.iter().enumerate() {
        let case_plus = i + 1;
        // input
        {
            let in_file_name = format!("{}c{}.in", filename_base, case_plus);
            let full_path = cases_dir_path.join(&in_file_name);
            if !full_path.exists() || overwrite_existing {
                fs::write(full_path, case.input.trim())
                    .unwrap_or_else(|_| panic!("Failed to write .in to {}", in_file_name.as_str()));
            }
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

struct ExampleWriterConfig {
    cases_dir_path: PathBuf,
    toml_dir_path: PathBuf
}

fn get_example_writer_config() -> ExampleWriterConfig {
    let root_path = env!("CARGO_MANIFEST_DIR");
    let mut test_data_path = PathBuf::from_str(root_path).unwrap();
    test_data_path.push("test_data");
    assert!(test_data_path.is_dir(), "test_data dir not found");

    let cases_dir_path = test_data_path.join("test_expec");
    assert!(cases_dir_path.is_dir(), "test_epxec dir not found");

    let toml_dir_path = test_data_path.join("toml_data");
    assert!(toml_dir_path.is_dir(), "toml_data dir not found");

    ExampleWriterConfig {
        cases_dir_path,
        toml_dir_path
    }
}

fn get_toml_paths(config: &ExampleWriterConfig) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let mut paths= config
        .toml_dir_path
        .read_dir()?
        .map(|single_entry| single_entry.map(|e| e.path()))
        .collect::<Result<Vec<_>, _>>()?;

    paths.retain(|p| p.extension().is_some_and(|ext| ext == "toml"));
    paths.sort();
    Ok(paths)
}


type FilterConfig = fn(&[Config]) -> Vec<&Config>;
pub fn update_all(data_filter: Option<FilterConfig>, overwrite_existing: bool) -> Result<(), Box<dyn Error>> {
    let config = get_example_writer_config();
    let toml_paths = get_toml_paths(&config)?;
    let toml_data = all_toml_data(&toml_paths)?;

    let toml_data_filtered: Vec<&Config> = match data_filter {
        Some(d_f) => d_f(&toml_data),
        None => toml_data.iter().collect()
    };
    toml_data_filtered.iter().for_each(|test_config|
        handle_toml_config(test_config, &config.cases_dir_path, overwrite_existing)
    );

    Ok(())
}

pub fn update_latest() -> Result<(), Box<dyn Error>> {
    fn latest_filter(full_data: &[Config]) -> Vec<&Config> {
        let mut result: Vec<&Config> = vec![];
        if let Some(first_element) = full_data.first() {
            let mut max_config = first_element;
            for single_data in full_data {
                if single_data.year > max_config.year ||
                    (single_data.year == max_config.year && single_data.day > max_config.day) {
                    max_config = single_data;
                }
            }
            result.push(max_config)
        }

        result
    }
    update_all(Some(latest_filter), true)
}