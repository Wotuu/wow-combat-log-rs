//! `wow-combat-log dump` and `wow-combat-log bench`: the command line tool of the PHP package
//! (`bin/wow-combat-log`), for comparing the two parsers line by line and timing them.

use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Write};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use wow_combat_log::dump::{LineParser, dump_result, write_float, write_str};

const EXIT_OUTPUT_FAILED: u8 = 1;
const EXIT_USAGE: u8 = 2;
const OUTPUT_BUFFER_BYTES: usize = 65536;

const USAGE: &str = "Usage:
  wow-combat-log dump <file|directory>...
  wow-combat-log bench [--runs=N] [--threads=N] <file|directory>...

dump   Parses every line and writes one JSON object per line to stdout (format: the PHP package's
       docs/dump-format.md), plus one JSON summary line per file and a total to stderr.
bench  Parses every line without output and reports timings as JSON on stdout. --threads=N
       parses files on N threads at once; the default, 1, compares with one PHP process.
";

enum Failure {
    Usage(String),
    Output(String),
}

impl From<io::Error> for Failure {
    fn from(error: io::Error) -> Self {
        Failure::Output(format!("Unable to write to the output: {error}"))
    }
}

#[derive(Debug, Default, Clone, Copy)]
struct Counts {
    lines: u64,
    events: u64,
    nulls: u64,
    errors: u64,
}

impl Counts {
    fn add(&mut self, other: Counts) {
        self.lines += other.lines;
        self.events += other.events;
        self.nulls += other.nulls;
        self.errors += other.errors;
    }

    fn json(&self) -> String {
        format!(
            r#""lines":{},"events":{},"nulls":{},"errors":{}"#,
            self.lines, self.events, self.nulls, self.errors
        )
    }
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let result = match arguments.first().map(String::as_str) {
        Some("dump") => parse_options(&arguments[1..], &[]).and_then(|(_, paths)| dump(&paths)),
        Some("bench") => parse_bench_arguments(&arguments[1..])
            .and_then(|(runs, threads, paths)| bench(runs, threads, &paths)),
        Some("help" | "--help" | "-h") => {
            print!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        _ => Err(Failure::Usage(String::new())),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(Failure::Output(message)) => {
            eprintln!("{message}");
            ExitCode::from(EXIT_OUTPUT_FAILED)
        }
        Err(Failure::Usage(message)) => {
            if !message.is_empty() {
                eprintln!("{message}\n");
            }
            eprint!("{USAGE}");
            ExitCode::from(EXIT_USAGE)
        }
    }
}

type Options = Vec<(String, String)>;

fn parse_options(
    arguments: &[String],
    allowed: &[&str],
) -> Result<(Options, Vec<String>), Failure> {
    let mut options = Vec::new();
    let mut paths = Vec::new();
    for argument in arguments {
        let Some(option) = argument.strip_prefix("--") else {
            paths.push(argument.clone());
            continue;
        };
        let (name, value) = option.split_once('=').unwrap_or((option, ""));
        if !allowed.contains(&name) {
            return Err(Failure::Usage(format!("Unknown option {argument}")));
        }
        options.push((name.to_string(), value.to_string()));
    }
    if paths.is_empty() {
        return Err(Failure::Usage("No files or directories given".to_string()));
    }
    Ok((options, paths))
}

fn parse_bench_arguments(arguments: &[String]) -> Result<(usize, usize, Vec<String>), Failure> {
    let (options, paths) = parse_options(arguments, &["runs", "threads"])?;
    let positive = |name: &str| -> Result<usize, Failure> {
        let value = options
            .iter()
            .rev()
            .find(|(option, _)| option == name)
            .map_or("1", |(_, value)| value.as_str());
        match value.parse::<usize>() {
            Ok(number) if number >= 1 && value.bytes().all(|byte| byte.is_ascii_digit()) => {
                Ok(number)
            }
            _ => Err(Failure::Usage(format!(
                "--{name} must be a positive integer, got \"{value}\""
            ))),
        }
    };
    Ok((positive("runs")?, positive("threads")?, paths))
}

/// Every file of `paths` in order; a directory contributes every regular file below it, sorted by
/// full path in byte order.
fn expand_paths(paths: &[String]) -> Result<Vec<PathBuf>, Failure> {
    let mut files = Vec::new();
    for path in paths {
        let path = Path::new(path);
        if path.is_file() {
            files.push(path.to_path_buf());
        } else if path.is_dir() {
            let mut directory_files = Vec::new();
            collect_files(path, &mut directory_files).map_err(|error| {
                Failure::Usage(format!("Unable to read {}: {error}", path.display()))
            })?;
            directory_files.sort_by(|left, right| {
                left.as_os_str()
                    .as_encoded_bytes()
                    .cmp(right.as_os_str().as_encoded_bytes())
            });
            files.extend(directory_files);
        } else {
            return Err(Failure::Usage(format!(
                "No such file or directory: {}",
                path.display()
            )));
        }
    }
    Ok(files)
}

fn collect_files(directory: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_files(&path, files)?;
        } else if path.is_file() {
            files.push(path);
        }
    }
    Ok(())
}

/// Reads `file` line by line the way the PHP tool does and parses every line, until `on_line`
/// breaks.
fn parse_file(
    file: &Path,
    on_line: impl FnMut(
        Result<Option<&wow_combat_log::Event<'_>>, &wow_combat_log::Error>,
    ) -> ControlFlow<()>,
) -> io::Result<()> {
    parse_reader(
        BufReader::with_capacity(1 << 16, File::open(file)?),
        on_line,
    )
}

/// [`parse_file`] for any reader.
fn parse_reader(
    mut reader: impl BufRead,
    mut on_line: impl FnMut(
        Result<Option<&wow_combat_log::Event<'_>>, &wow_combat_log::Error>,
    ) -> ControlFlow<()>,
) -> io::Result<()> {
    let mut parser = LineParser::new();
    let mut bytes = Vec::new();
    loop {
        bytes.clear();
        if reader.read_until(b'\n', &mut bytes)? == 0 {
            return Ok(());
        }
        let mut line = bytes.as_slice();
        line = line.strip_suffix(b"\n").unwrap_or(line);
        line = line.strip_suffix(b"\r").unwrap_or(line);
        let line = String::from_utf8_lossy(line);
        if parser.parse_line(&line, &mut on_line).is_break() {
            return Ok(());
        }
    }
}

fn count(
    counts: &mut Counts,
    result: Result<Option<&wow_combat_log::Event<'_>>, &wow_combat_log::Error>,
) {
    counts.lines += 1;
    match result {
        Ok(Some(_)) => counts.events += 1,
        Ok(None) => counts.nulls += 1,
        Err(_) => counts.errors += 1,
    }
}

fn dump(paths: &[String]) -> Result<(), Failure> {
    let files = expand_paths(paths)?;
    let mut stdout = io::stdout().lock();
    let mut totals = Counts::default();
    for file in &files {
        let reader = File::open(file).map(|file| BufReader::with_capacity(1 << 16, file));
        let counts = reader
            .and_then(|reader| dump_lines(reader, &mut stdout))
            .map_err(|error| {
                Failure::Output(format!("Unable to read {}: {error}", file.display()))
            })??;

        let mut report = String::from("{\"file\":");
        write_str(&mut report, &file.to_string_lossy());
        eprintln!("{report},{}}}", counts.json());
        totals.add(counts);
    }
    eprintln!(
        "{{\"total\":{{\"files\":{},{}}}}}",
        files.len(),
        totals.json()
    );
    Ok(())
}

/// Dumps every line of `reader` to `out`, in chunks of about [`OUTPUT_BUFFER_BYTES`]; stops
/// reading at the first write that fails. The outer error is a read error.
fn dump_lines(reader: impl BufRead, out: &mut impl Write) -> io::Result<Result<Counts, Failure>> {
    let mut counts = Counts::default();
    let mut buffer = String::with_capacity(OUTPUT_BUFFER_BYTES * 2);
    let mut write_failure = None;
    parse_reader(reader, |result| {
        count(&mut counts, result);
        dump_result(&mut buffer, result);
        buffer.push('\n');
        if buffer.len() < OUTPUT_BUFFER_BYTES {
            return ControlFlow::Continue(());
        }
        let written = out.write_all(buffer.as_bytes());
        buffer.clear();
        match written {
            Ok(()) => ControlFlow::Continue(()),
            Err(error) => {
                write_failure = Some(error);
                ControlFlow::Break(())
            }
        }
    })?;
    if let Some(error) = write_failure {
        return Ok(Err(error.into()));
    }
    Ok(out
        .write_all(buffer.as_bytes())
        .and_then(|()| out.flush())
        .map(|()| counts)
        .map_err(Failure::from))
}

struct Run {
    wall_seconds: f64,
    lines_per_second: Option<f64>,
}

fn bench(runs: usize, threads: usize, paths: &[String]) -> Result<(), Failure> {
    let files = expand_paths(paths)?;
    let mut results = Vec::with_capacity(runs);
    let mut counts = Counts::default();
    for _ in 0..runs {
        let started = Instant::now();
        counts = parse_files(&files, threads)
            .map_err(|error| Failure::Output(format!("Unable to read a file: {error}")))?;
        let wall_seconds = started.elapsed().as_secs_f64();
        results.push(Run {
            wall_seconds: round(wall_seconds, 6),
            lines_per_second: (wall_seconds > 0.0)
                .then(|| round(counts.lines as f64 / wall_seconds, 1)),
        });
    }

    let lines_per_second: Vec<f64> = results
        .iter()
        .filter_map(|run| run.lines_per_second)
        .collect();
    let median_lines_per_second = median(&lines_per_second);
    let wall_seconds: Vec<f64> = results.iter().map(|run| run.wall_seconds).collect();
    let min = lines_per_second.iter().copied().reduce(f64::min);
    let max = lines_per_second.iter().copied().reduce(f64::max);
    let spread = match (min, max, median_lines_per_second) {
        (Some(min), Some(max), Some(median)) if median > 0.0 => {
            Some(round((max - min) / median, 4))
        }
        _ => None,
    };

    let run_lines: Vec<String> = results
        .iter()
        .map(|run| {
            format!(
                "        {{\n            \"wall_seconds\": {},\n            \"lines_per_second\": {}\n        }}",
                float(Some(run.wall_seconds)),
                float(run.lines_per_second)
            )
        })
        .collect();
    let mut report = String::from("{\n    \"timed_region\": ");
    write_str(
        &mut report,
        "Per run: opening and reading every file line by line, and CombatLogEntry::parse_event() on every line. File reading is inside the timed region; no output is produced.",
    );
    let peak_memory_bytes =
        peak_memory_bytes().map_or("null".to_string(), |bytes| bytes.to_string());
    report.push_str(&format!(
        ",
    \"files\": {files},
    \"lines\": {lines},
    \"events\": {events},
    \"nulls\": {nulls},
    \"errors\": {errors},
    \"runs\": [
{runs}
    ],
    \"median_wall_seconds\": {median_wall_seconds},
    \"median_lines_per_second\": {median_lines_per_second},
    \"spread\": {{
        \"min_lines_per_second\": {min},
        \"max_lines_per_second\": {max},
        \"max_minus_min_over_median\": {spread}
    }},
    \"peak_memory_bytes\": {peak_memory_bytes},
    \"threads\": {threads},
    \"profile\": \"{profile}\"
}}
",
        files = files.len(),
        lines = counts.lines,
        events = counts.events,
        nulls = counts.nulls,
        errors = counts.errors,
        runs = run_lines.join(",\n"),
        median_wall_seconds = float(median(&wall_seconds)),
        median_lines_per_second = float(median_lines_per_second),
        min = float(min),
        max = float(max),
        spread = float(spread),
        profile = if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        },
    ));
    let mut stdout = io::stdout().lock();
    stdout.write_all(report.as_bytes())?;
    stdout.flush()?;
    Ok(())
}

/// Parses every file, `threads` files at a time.
fn parse_files(files: &[PathBuf], threads: usize) -> io::Result<Counts> {
    let next = AtomicUsize::new(0);
    let totals = Mutex::new(Ok(Counts::default()));
    let work = || {
        let mut counts = Counts::default();
        let mut failure = None;
        loop {
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some(file) = files.get(index) else {
                break;
            };
            let parsed = parse_file(file, |result| {
                count(&mut counts, result);
                ControlFlow::Continue(())
            });
            if let Err(error) = parsed {
                failure = Some(error);
                break;
            }
        }
        let mut totals = totals
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        match (failure, totals.as_mut()) {
            (Some(error), _) => *totals = Err(error),
            (None, Ok(totals)) => totals.add(counts),
            (None, Err(_)) => {}
        }
    };
    if threads == 1 {
        work();
    } else {
        std::thread::scope(|scope| {
            for _ in 0..threads {
                scope.spawn(work);
            }
        });
    }
    totals
        .into_inner()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn round(value: f64, decimals: i32) -> f64 {
    let factor = 10f64.powi(decimals);
    (value * factor).round() / factor
}

fn median(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mut values = values.to_vec();
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    let median = if values.len() % 2 == 1 {
        values[middle]
    } else {
        (values[middle - 1] + values[middle]) / 2.0
    };
    Some(round(median, 6))
}

/// A report number as PHP's `json_encode()` with `JSON_PRESERVE_ZERO_FRACTION` writes it.
fn float(value: Option<f64>) -> String {
    match value {
        Some(value) if value.is_finite() && value.fract() == 0.0 => format!("{value:.1}"),
        Some(value) => {
            let mut out = String::new();
            write_float(&mut out, value);
            out
        }
        None => "null".to_string(),
    }
}

/// The resident set size high-water mark, on Linux.
fn peak_memory_bytes() -> Option<u64> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|line| line.starts_with("VmHWM:"))?;
    let kilobytes: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kilobytes * 1024)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A writer whose every write fails, counting the attempts.
    struct FailingWriter {
        writes: usize,
    }

    impl Write for FailingWriter {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            self.writes += 1;
            Err(io::Error::other("full"))
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn dump_lines_given_failing_output_stops_reading_at_the_first_failed_write() {
        // Arrange
        let line = "5/15/2024 21:20:13.0450  ZONE_CHANGE,2290,\"Test Zone\",8\n";
        let input = line.repeat(5000);
        let mut reader = io::Cursor::new(input.as_bytes());
        let mut out = FailingWriter { writes: 0 };

        // Act
        let result = dump_lines(&mut reader, &mut out).unwrap();

        // Assert
        assert!(matches!(result, Err(Failure::Output(_))));
        assert_eq!(out.writes, 1);
        assert!(reader.position() < input.len() as u64 / 2);
    }
}
