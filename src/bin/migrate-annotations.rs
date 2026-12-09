use std::{env, error::Error, process};

use message_search::ReadStore;

const USAGE: &str = "Usage: migrate-annotations DATABASE AUTH0_SUBJECT\nAssigns all unowned annotations in DATABASE to AUTH0_SUBJECT.";

fn main() -> Result<(), Box<dyn Error>> {
    let args = env::args_os().skip(1).collect::<Vec<_>>();
    if args.len() != 2 {
        eprintln!("{USAGE}");
        process::exit(2);
    }
    let database = &args[0];
    let subject = args[1].to_str().ok_or(USAGE)?;
    let mut store = ReadStore::open(database)?;
    let assigned = store.assign_unowned_annotations(subject)?;
    println!("Assigned {assigned} unowned annotation(s) to the selected Auth0 subject.");
    Ok(())
}
