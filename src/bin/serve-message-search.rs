use std::{env, error::Error, path::PathBuf};

use message_search::http::{DEFAULT_PORT, LocalService, annotations, browser};

const USAGE: &str = "Usage: serve-message-search DATABASE [PORT]\n\
    Listens on 127.0.0.1. Default port: 8987. Use 0 to select a free port.";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if matches!(args.as_slice(), [flag] if flag == "--help" || flag == "-h") {
        println!("{USAGE}");
        return Ok(());
    }
    let (database, port) = match args.as_slice() {
        [database] => (database, DEFAULT_PORT),
        [database, port] => (database, port.to_str().ok_or(USAGE)?.parse()?),
        _ => return Err(USAGE.into()),
    };
    let service = LocalService::bind(PathBuf::from(database), port).await?;
    println!("Message Search API at {}", service.origin());
    service
        .serve(annotations::routes().merge(browser::routes()))
        .await?;
    Ok(())
}
