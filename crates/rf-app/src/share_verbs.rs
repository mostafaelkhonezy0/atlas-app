//! The "Share to Freezer" row in Explorer's right-click menu.
//!
//! Two keys under `HKCU\Software\Classes`: `*` for a file and `Directory` for a folder. The row starts this same program with
//! `--share-to "<path>"`, which copies the item into the shared folder and ends at once, so a right-click never waits for a window.
//! Written with `reg.exe` rather than the registry API: it is four small values, and a process that ends is cheaper to keep right
//! than unsafe calls this build cannot test.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The switch the row passes a path with.
pub const ARG: &str = "--share-to";

/// The words on the row.
const MENU: &str = "Share to Freezer";

/// The marker that says the row was put in the menu for this installation: written in the program's folder, so an update that
/// moves the program writes the row again with the new path.
const MARKER: &str = "share-verbs";

fn reg(args: &[&str]) -> bool {
    Command::new("reg")
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Puts the row in the menu for every file and every folder, once per installation.
pub fn install(exe: &Path) {
    let app_dir = exe.parent();
    if let Some(dir) = app_dir {
        if dir.join(MARKER).exists() {
            return;
        }
    }
    let exe = exe.display().to_string();
    let command = format!("\"{exe}\" {ARG} \"%1\"");
    for base in [r"Software\Classes\*\shell\FreezerShareTo", r"Software\Classes\Directory\shell\FreezerShareTo"] {
        let key = format!("HKCU\\{base}");
        reg(&["add", &key, "/ve", "/t", "REG_SZ", "/d", MENU, "/f"]);
        reg(&["add", &key, "/v", "Icon", "/t", "REG_SZ", "/d", &format!("{exe},0"), "/f"]);
        reg(&["add", &format!("{key}\\command"), "/ve", "/t", "REG_SZ", "/d", &command, "/f"]);
    }
    if let Some(dir) = app_dir {
        let _ = std::fs::write(dir.join(MARKER), b"1");
    }
}

/// Whether the command line is the row's.
pub fn is_arg(arg: Option<&str>) -> bool {
    arg == Some(ARG)
}

/// Copies what the row passed into the shared folder. Answers the exit code: 0 when at least one item was copied, 2 when nothing
/// on the command line exists any more, 3 when the item was already the folder itself, 1 when the copy failed.
pub fn run(paths: &[String]) -> i32 {
    let settings = crate::settings::Settings::load_raw();
    let paths: Vec<PathBuf> = paths.iter().map(PathBuf::from).filter(|p| p.exists()).collect();
    if paths.is_empty() {
        return 2;
    }
    match crate::share_folder::copy_into_share(&settings, &paths) {
        Ok(0) => 3,
        Ok(_) => 0,
        Err(_) => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_row_switch_is_the_row() {
        assert!(is_arg(Some("--share-to")));
        assert!(!is_arg(Some("--settings=files/share")));
        assert!(!is_arg(None));
    }

    #[test]
    fn nothing_on_the_command_line_that_exists_is_a_refusal() {
        assert_eq!(run(&[]), 2);
        assert_eq!(run(&["C:/definitely/not/here-".to_string() + "atlas.txt"]), 2);
    }
}
