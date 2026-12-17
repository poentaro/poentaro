//! `poentaro-config FILE.poentaro` prints it as a config file.

use std::process::ExitCode;

fn main() -> ExitCode {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("usage: poentaro-config FILE.poentaro");
        return ExitCode::FAILURE;
    };
    let source = match std::fs::read_to_string(&path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("{path}: {error}");
            return ExitCode::FAILURE;
        }
    };
    match poentaro_config::convert(&source) {
        Ok(config) => {
            print!("{config}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            for problem in error.problems {
                eprintln!("{}", problem.render(&path, &source));
            }
            ExitCode::FAILURE
        }
    }
}
