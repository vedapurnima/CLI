use anyhow::Result;
use std::fs;
use std::path::Path;
use std::env;

#[derive(Debug)]
struct FileEntry {
    name: String,
    size: u64,
    is_dir: bool,
}

fn main() -> Result<()> {
    // Take directory path from CLI arguments, or default to current dir
    let args: Vec<String> = env::args().collect();
    let dir = if args.len() > 1 {
        &args[1]
    } else {
        "."
    };

    // Read directory entries
    let mut entries: Vec<FileEntry> = Vec::new();

    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let metadata = fs::metadata(&path)?;

        let name = path.file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();

        let is_dir = metadata.is_dir();
        let size = if is_dir { 0 } else { metadata.len() };

        entries.push(FileEntry { name, size, is_dir });
    }

    // Example: Sort by name (could extend to size)
    entries.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    // Print results
    for e in entries {
        if e.is_dir {
            // Blue for directories
            println!("\x1b[34m{}/\x1b[0m", e.name);
        } else {
            println!("{} ({} KB)", e.name, e.size / 1024);
        }
    }

    Ok(())
}
