//! Command-line tool: cleans the metadata of every EPUB in a folder.
//!
//! It uses the same `elibrary::library` code as the GUI: it scans the folder,
//! asks the BnF catalogue for each book, writes the best match into the EPUB,
//! then prints the file name and the metadata the file now stores.
//!
//! Usage:
//!
//! ```text
//! cargo run --bin elibrary-cli -- <folder>
//! ```

use std::env;
use std::path::Path;
use std::process::ExitCode;

use elibrary_bnf::clean_epub;
use elibrary_epub::collect_epubs;

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let Some(folder) = args.next() else {
        eprintln!("Usage: elibrary-cli <folder>");
        return ExitCode::from(2);
    };
    if args.next().is_some() {
        eprintln!("Usage: elibrary-cli <folder>");
        return ExitCode::from(2);
    }

    let folder = Path::new(&folder);
    if !folder.is_dir() {
        eprintln!("Not a folder: {}", folder.display());
        return ExitCode::from(2);
    }

    let epubs = collect_epubs(folder);
    if epubs.is_empty() {
        println!("No .epub files in that folder.");
        return ExitCode::SUCCESS;
    }

    let total = epubs.len();
    let mut cleaned = 0usize;
    let mut failures = 0usize;

    for (index, path) in epubs.iter().enumerate() {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string());
        println!("[{}/{}] {name}", index + 1, total);

        match clean_epub(path) {
            Ok(details) => {
                cleaned += 1;
                for (label, value) in &details.entries {
                    println!("    {label}: {value}");
                }
            }
            Err(error) => {
                failures += 1;
                println!("    Failed: {error}");
            }
        }
    }

    println!();
    match failures {
        0 => println!("Cleaned {cleaned} of {total} books."),
        _ => println!("Cleaned {cleaned} of {total} books; {failures} failed."),
    }

    if failures == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
