use std::{
    env,
    error::Error,
    fs,
    io::{self, Cursor},
    net::{IpAddr, Ipv4Addr, SocketAddr},
    path::{Component, Path, PathBuf},
};

use message_search::{
    GuardedWrite, ReadStore,
    http::{DEFAULT_PORT, LocalService, annotations, browser},
};
use zip::ZipArchive;

#[path = "import-messagehub/source.rs"]
mod source;

const CORPUS_ZIP: &[u8] = include_bytes!("../../data/sermons.zip");
const CORPUS_VERSION: &str = "1";
const USAGE: &str = "Usage: message-search [--data-dir PATH] [--host ADDRESS] [--port PORT]\n\
    Unpacks the bundled sermons, initializes the database, then serves the API.\n\
    Defaults: application data directory, 127.0.0.1, port 8987.";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let options = Options::parse()?;
    let data_dir = options.data_dir.unwrap_or(default_data_dir()?);
    fs::create_dir_all(&data_dir)?;
    prepare_corpus(&data_dir)?;
    let database = data_dir.join("message-search.sqlite");
    import_corpus(&data_dir, &database)?;

    let service =
        LocalService::bind_on(&database, SocketAddr::new(options.host, options.port)).await?;
    println!("Message Search API at {}", service.origin());
    service
        .serve(annotations::routes().merge(browser::routes()))
        .await?;
    Ok(())
}

struct Options {
    data_dir: Option<PathBuf>,
    host: IpAddr,
    port: u16,
}

impl Options {
    fn parse() -> Result<Self, Box<dyn Error>> {
        let mut options = Self {
            data_dir: env::var_os("MESSAGE_SEARCH_DATA_DIR").map(PathBuf::from),
            host: Ipv4Addr::LOCALHOST.into(),
            port: DEFAULT_PORT,
        };
        let mut args = env::args_os().skip(1);
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--help" | "-h") => {
                    println!("{USAGE}");
                    std::process::exit(0);
                }
                Some("--data-dir") => {
                    options.data_dir = Some(PathBuf::from(args.next().ok_or(USAGE)?))
                }
                Some("--host") => {
                    options.host = args.next().ok_or(USAGE)?.to_str().ok_or(USAGE)?.parse()?
                }
                Some("--port") => {
                    options.port = args.next().ok_or(USAGE)?.to_str().ok_or(USAGE)?.parse()?
                }
                _ => return Err(USAGE.into()),
            }
        }
        Ok(options)
    }
}

fn default_data_dir() -> io::Result<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        return Ok(env::var_os("HOME")
            .map(PathBuf::from)
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "HOME is not set"))?
            .join("Library/Application Support/Message Search"));
    }
    #[cfg(not(target_os = "macos"))]
    {
        if let Some(path) = env::var_os("XDG_DATA_HOME") {
            return Ok(PathBuf::from(path).join("message-search"));
        }
        Ok(env::var_os("HOME")
            .map(PathBuf::from)
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "HOME is not set"))?
            .join(".local/share/message-search"))
    }
}

fn prepare_corpus(data_dir: &Path) -> Result<(), Box<dyn Error>> {
    let marker = data_dir.join(".corpus-unpacked-v1");
    if marker.exists() && data_dir.join("sermons").is_dir() {
        return Ok(());
    }
    fs::create_dir_all(data_dir.join("sermons"))?;
    let mut archive = ZipArchive::new(Cursor::new(CORPUS_ZIP))?;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        let name = entry.name()?.replace('\\', "/");
        if !name.starts_with("sermons/") || !name.ends_with(".json") {
            continue;
        }
        let relative = Path::new(&name);
        if relative
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
        {
            return Err(format!("unsafe path in bundled archive: {name}").into());
        }
        let destination = data_dir.join(relative);
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut output = fs::File::create(destination)?;
        io::copy(&mut entry, &mut output)?;
    }
    fs::write(marker, CORPUS_VERSION)?;
    Ok(())
}

fn import_corpus(data_dir: &Path, database: &Path) -> Result<(), Box<dyn Error>> {
    let marker = data_dir.join(".corpus-imported-v1");
    if database.exists() && marker.exists() && fs::read_to_string(&marker)? == CORPUS_VERSION {
        return Ok(());
    }
    let mut paths = fs::read_dir(data_dir.join("sermons"))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect::<Vec<_>>();
    paths.sort();
    if paths.is_empty() {
        return Err("bundled sermon archive contains no sermon files".into());
    }

    let mut store = ReadStore::open(database)?;
    let mut imported = 0usize;
    for path in &paths {
        let code = path
            .file_stem()
            .and_then(|value| value.to_str())
            .ok_or("invalid sermon filename")?;
        let raw = source::read_sermon(&data_dir.join("sermons"), code)
            .map_err(|error| format!("could not load sermon {code}: {error:?}"))?;
        let sermon = source::canonicalize(raw)
            .map_err(|error| format!("could not parse sermon {code}: {error}"))?;
        let passages = sermon
            .passages
            .iter()
            .map(|passage| message_search::PassageInput {
                source_key: &passage.key,
                passage_number: passage.number,
                text: &passage.text,
                spans: &passage.spans,
            })
            .collect::<Vec<_>>();
        let input = message_search::SermonInput {
            source_key: &sermon.key,
            title: &sermon.title,
            date_code: &sermon.date_code,
            passages: &passages,
        };
        match store.write_sermon_guarded(&input)? {
            GuardedWrite::Imported(_) => imported += 1,
            GuardedWrite::NeedsReview(review) => {
                return Err(format!("sermon {code} needs review: {review:?}").into());
            }
        }
    }
    if imported != paths.len() {
        return Err("not all bundled sermons were imported".into());
    }
    fs::write(marker, CORPUS_VERSION)?;
    Ok(())
}
