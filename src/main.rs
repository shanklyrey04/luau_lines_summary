mod analyser;
mod finder;

use analyser::{FileResult, LinesResult};
use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() {
    let mut args = env::args();
    args.next(); // skip first arg; usually it's the executable path

    let Some(path_arg) = args.next() else {
        eprintln!("No file or folder path defined");
        return;
    };

    let path = Path::new(&path_arg);
    let mut paths_to_read: Vec<PathBuf> = match finder::list_paths(path) {
        Ok(path_vec) => path_vec,
        Err(finder_error) => {
            eprintln!("Error for path {} - {}", path_arg, finder_error);
            return;
        }
    };

    if paths_to_read.is_empty() {
        eprintln!("No .luau files were found in the given directory");
        return;
    }

    paths_to_read.sort();

    let mut combined_lines = LinesResult::default();

    for path in paths_to_read {
        let file_contents = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(err) => {
                eprintln!("Failed to read file {} - {}", path.display(), err);
                continue;
            }
        };

        let result = analyser::analyse_text(&file_contents);
        combined_lines.combine(&result.lines);
        print_results(&path, &result);
    }

    println!("Total line results:");
    print_line_count(&combined_lines);
}

fn print_results(path: &Path, result: &FileResult) {
    println!("Line results of {}:\n", path.display());
    print_line_count(&result.lines);

    if !result.todos.is_empty() {
        println!("\nTODO's in {}:", path.display());

        for todo in &result.todos {
            println!("{}: {}", todo.line_number, todo.text)
        }
    }

    println!();
}

fn print_line_count(lines: &LinesResult) {
    println!(
        "Code: {}\nComments: {}\nBlank: {}",
        lines.code, lines.comment, lines.blank
    );
    println!("\nTotal: {}", lines.total_lines());
}
