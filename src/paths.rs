//! Paths used throughout the program.

use clap::crate_name;
use directories::ProjectDirs;
use std::path::PathBuf;
use std::sync::LazyLock;

/// Absolute path to the exclude file.
pub static EXCLUDE_FILE_PATH: LazyLock<PathBuf> = LazyLock::new(|| {
    let mut exclude_file_path = ProjectDirs::from("", crate_name!(), crate_name!())
        .unwrap()
        .config_local_dir()
        .to_path_buf();
    exclude_file_path.push("exclude.txt");
    exclude_file_path
});

/// Absolute path to the history directory.
pub static HISTORY_DIR_PATH: LazyLock<PathBuf> = LazyLock::new(|| {
    let mut history_dir_path = ProjectDirs::from("", crate_name!(), crate_name!())
        .unwrap()
        .config_local_dir()
        .to_path_buf();
    history_dir_path.push("history");
    history_dir_path
});

/// Absolute path to the backup directory.
pub static BACKUP_DIR_PATH: LazyLock<PathBuf> = LazyLock::new(|| {
    let mut backup_dir_path = ProjectDirs::from("", crate_name!(), crate_name!())
        .unwrap()
        .config_local_dir()
        .to_path_buf();
    backup_dir_path.push("backups");
    backup_dir_path
});

#[cfg(test)]
pub mod tests {
    use std::path::PathBuf;
    use std::sync::LazyLock;

    /// Absolute path to the "temporary" directory, where test files live.
    pub static TMP_DIR_PATH: LazyLock<PathBuf> = LazyLock::new(|| {
        let mut tmp_dir = std::env::current_dir().unwrap();
        tmp_dir.push(".tmp");
        tmp_dir
    });
}
