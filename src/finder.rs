use std::fmt;
use std::fmt::Formatter;
use std::io;
use std::path::{Path, PathBuf};

pub enum FinderError {
    Read(io::Error),
    UnknownType,
    NotFound,
}

impl fmt::Display for FinderError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            FinderError::NotFound => write!(f, "path not found"),
            FinderError::UnknownType => write!(f, "unknown path type"),
            FinderError::Read(io_err) => write!(f, "{}", io_err),
        }
    }
}

pub fn list_paths(path: &Path) -> Result<Vec<PathBuf>, FinderError> {
    let mut paths_to_read: Vec<PathBuf> = Vec::new();

    if path.is_file() {
        paths_to_read.push(PathBuf::from(path));
    } else if path.is_dir() {
        let read_result = path.read_dir();
        let dir_iter = match read_result {
            Ok(res) => res,
            Err(io_err) => {
                return Err(FinderError::Read(io_err));
            }
        };

        for dir_entry in dir_iter {
            let dir_entry = match dir_entry {
                Ok(dir_info) => dir_info,
                Err(err) => {
                    eprintln!("Failed to enumerate a path - {}", err);
                    continue;
                }
            };

            let file_type = match dir_entry.file_type() {
                Ok(file_type) => file_type,
                Err(err) => {
                    eprintln!("Failed to verify path type - {}", err);
                    continue;
                }
            };

            if file_type.is_file()
                && let Some(ext) = dir_entry.path().extension()
                && ext == "luau"
            {
                paths_to_read.push(dir_entry.path());
            } else if file_type.is_dir() {
                let subdir_result = list_paths(&dir_entry.path());
                let mut subdir_paths = match subdir_result {
                    Ok(paths) => paths,
                    Err(finder_error) => {
                        eprintln!(
                            "Error with path {} - {}",
                            dir_entry.path().display(),
                            finder_error
                        );
                        continue;
                    }
                };
                paths_to_read.append(&mut subdir_paths);
            }
        }
    } else if !path.exists() {
        return Err(FinderError::NotFound);
    } else {
        return Err(FinderError::UnknownType);
    }

    Ok(paths_to_read)
}
