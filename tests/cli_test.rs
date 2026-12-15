//! The `wow-combat-log` binary: file handling, exit codes and the bench report.
#![cfg(feature = "cli")]

use std::fs::{self, File};
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

const VERSION_LINE: &str = "5/15/2024 21:20:13.0450  COMBAT_LOG_VERSION,20,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,10.1.0,PROJECT_ID,1";
const ZONE_CHANGE_LINE: &str = "5/15/2024 21:20:13.0450  ZONE_CHANGE,2290,\"Test Zone\",8";

/// A fresh directory under the target directory for one test.
fn scratch(name: &str) -> PathBuf {
    let directory = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    directory
}

fn run(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_wow-combat-log"))
        .args(arguments)
        .output()
        .unwrap()
}

#[test]
fn dump_given_two_files_resets_the_version_per_file() {
    // Arrange
    let directory = scratch("dump_resets_version");
    fs::write(
        directory.join("a.log"),
        format!("{VERSION_LINE}\n{ZONE_CHANGE_LINE}\n"),
    )
    .unwrap();
    fs::write(directory.join("b.log"), format!("{ZONE_CHANGE_LINE}\r\n")).unwrap();

    // Act
    let output = run(&["dump", directory.to_str().unwrap()]);

    // Assert
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 3);
    assert!(lines[1].contains(r#""getCombatLogVersion":20010001000,"#));
    let latest_retail = wow_combat_log::CombatLogVersion::latest_retail();
    assert!(lines[2].contains(&format!(r#""getCombatLogVersion":{latest_retail},"#)));
    assert!(
        lines[2].contains(
            r#""getRawEvent":"5/15/2024 21:20:13.0450  ZONE_CHANGE,2290,\"Test Zone\",8","#
        )
    );
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.ends_with(
        "{\"total\":{\"files\":2,\"lines\":3,\"events\":3,\"nulls\":0,\"errors\":0}}\n"
    ));
}

#[test]
fn dump_given_missing_path_exits_with_usage_error() {
    // Arrange
    let directory = scratch("dump_missing_path");

    // Act
    let output = run(&["dump", directory.join("missing.log").to_str().unwrap()]);

    // Assert
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
}

#[test]
fn dump_given_full_output_exits_with_output_error() {
    // Arrange
    let directory = scratch("dump_full_output");
    let log = directory.join("a.log");
    fs::write(&log, format!("{ZONE_CHANGE_LINE}\n").repeat(2000)).unwrap();
    let full = File::options().write(true).open("/dev/full").unwrap();

    // Act
    let output = Command::new(env!("CARGO_BIN_EXE_wow-combat-log"))
        .args(["dump", log.to_str().unwrap()])
        .stdout(Stdio::from(full))
        .output()
        .unwrap();

    // Assert
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn bench_given_runs_reports_every_run_and_the_counts() {
    // Arrange
    let directory = scratch("bench_runs");
    fs::write(
        directory.join("a.log"),
        format!("{VERSION_LINE}\n{ZONE_CHANGE_LINE}\nnot a line\n"),
    )
    .unwrap();

    // Act
    let output = run(&["bench", "--runs=3", directory.to_str().unwrap()]);

    // Assert
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(stdout.matches("\"wall_seconds\":").count(), 3);
    for field in [
        "\"files\": 1,",
        "\"lines\": 3,",
        "\"events\": 2,",
        "\"nulls\": 0,",
        "\"errors\": 1,",
        "\"median_lines_per_second\":",
        "\"max_minus_min_over_median\":",
        "\"peak_memory_bytes\":",
        "\"threads\": 1,",
    ] {
        assert!(stdout.contains(field), "{field} missing from {stdout}");
    }
}
