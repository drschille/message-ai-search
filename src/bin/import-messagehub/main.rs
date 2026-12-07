mod source;

use std::{
    collections::BTreeMap,
    env,
    error::Error,
    fs, io,
    path::{Path, PathBuf},
    process::ExitCode,
};

use message_search::{GuardedWrite, ReadStore, StoreError};
use serde::Serialize;
use source::{FileProblem, canonicalize, read_sermon};

const USAGE: &str = "Usage: import-messagehub DOWNLOAD_DIR DATABASE\n\
    Reads DOWNLOAD_DIR/inventory.json and DOWNLOAD_DIR/sermons/*.json.\n\
    Writes a JSON reconciliation report to stdout.";

#[derive(Serialize)]
struct Report {
    inventory: PathBuf,
    expected_count: usize,
    imported: BTreeMap<String, Imported>,
    duplicates: BTreeMap<String, usize>,
    missing: Vec<String>,
    invalid: BTreeMap<String, String>,
    excluded: BTreeMap<String, &'static str>,
    review: BTreeMap<String, Review>,
    failed: BTreeMap<String, String>,
}

#[derive(Serialize)]
struct Imported {
    sermon_id: String,
    passages: usize,
}

#[derive(Serialize)]
struct Review {
    missing_numbers: Vec<u32>,
    duplicate_numbers: Vec<u32>,
}

impl Report {
    fn complete(&self) -> bool {
        self.expected_count > 0
            && self.imported.len() == self.expected_count
            && self.duplicates.is_empty()
            && self.invalid.is_empty()
    }
}

fn import(download_dir: &Path, database: &Path) -> Result<Report, Box<dyn Error>> {
    let inventory_path = download_dir.join("inventory.json");
    let inventory = source::inventory(&fs::read(&inventory_path)?)?;
    let mut store = ReadStore::open(database)?;
    let mut report = Report {
        inventory: inventory_path,
        expected_count: inventory.codes.len(),
        imported: BTreeMap::new(),
        duplicates: inventory.duplicates,
        missing: Vec::new(),
        invalid: inventory.invalid,
        excluded: inventory.excluded,
        review: BTreeMap::new(),
        failed: BTreeMap::new(),
    };
    let sermons = download_dir.join("sermons");
    for code in inventory.codes.into_values() {
        let raw = match read_sermon(&sermons, &code) {
            Ok(raw) => raw,
            Err(FileProblem::Missing) => {
                report.missing.push(code);
                continue;
            }
            Err(FileProblem::Invalid(error)) => {
                report.invalid.insert(code, error);
                continue;
            }
        };
        let sermon = match canonicalize(raw) {
            Ok(sermon) => sermon,
            Err(error) => {
                report.invalid.insert(code, error);
                continue;
            }
        };
        match sermon.write(&mut store) {
            Ok(GuardedWrite::Imported(sermon_id)) => {
                report.imported.insert(
                    code,
                    Imported {
                        sermon_id,
                        passages: sermon.passages.len(),
                    },
                );
            }
            Ok(GuardedWrite::NeedsReview(review)) => {
                report.review.insert(
                    code,
                    Review {
                        missing_numbers: review.missing_numbers,
                        duplicate_numbers: review.duplicate_numbers,
                    },
                );
            }
            Err(StoreError::InvalidInput(message)) => {
                report.invalid.insert(code, message.into());
            }
            Err(error) => {
                report.failed.insert(code, error.to_string());
            }
        }
    }
    Ok(report)
}

fn run() -> Result<ExitCode, Box<dyn Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.as_slice() {
        [flag] if flag == "--help" || flag == "-h" => {
            println!("{USAGE}");
            Ok(ExitCode::SUCCESS)
        }
        [download_dir, database] => {
            let report = import(Path::new(download_dir), Path::new(database))?;
            use io::Write;
            let mut stdout = io::stdout().lock();
            serde_json::to_writer_pretty(&mut stdout, &report)?;
            writeln!(stdout)?;
            Ok(if report.complete() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            })
        }
        _ => Err(USAGE.into()),
    }
}

fn main() -> ExitCode {
    run().unwrap_or_else(|error| {
        eprintln!("import-messagehub: {error}");
        ExitCode::from(2)
    })
}
