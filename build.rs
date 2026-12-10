use std::{env, fs, io::Write, path::PathBuf};

use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

const SKILL_FILES: &[&str] = &[
    "SKILL.md",
    "INSTALL.md",
    "references/api-v1.md",
    "references/verification.md",
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").ok_or("Cargo OUT_DIR is missing")?);
    let mut archive = ZipWriter::new(fs::File::create(out_dir.join("message-search.zip"))?);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    for entry in SKILL_FILES {
        let source = format!("skills/message-search/{entry}");
        println!("cargo:rerun-if-changed={source}");
        archive.start_file(format!("skills/message-search/{entry}"), options)?;
        archive.write_all(&fs::read(source)?)?;
    }
    archive.finish()?;
    Ok(())
}
