use jwalk::WalkDir;
use rayon::prelude::*;
use std::cmp::Reverse;
use std::fs::OpenOptions;
use std::io::{BufWriter, Write};
use std::path::PathBuf;

#[derive(Debug)]
struct FileInfo {
    size: u64,
    path: PathBuf,
}

fn main() -> std::io::Result<()> {
    let root = r"C:\";
    let output_file_path = "file_map.csv";

    let mut file_info: Vec<FileInfo> = WalkDir::new(root)
        .follow_links(false)
        .skip_hidden(false)
        .into_iter()
        .filter_map(|entry| {
            let entry = entry.ok()?;
            if !entry.file_type().is_file() {
                return None;
            }

            let size = entry.metadata().ok()?.len();

            Some(FileInfo {
                size,
                path: entry.path(),
            })
        })
        .collect();

    file_info.par_sort_unstable_by_key(|f| Reverse(f.size));

    println!("Top 10 Largest Files:");
    for f in file_info.iter().take(10) {
        println!("{} - {:.2} MB", f.path.display(), f.size as f64 / 1_048_576.0);
    }

    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(output_file_path)?;

    let mut writer = BufWriter::with_capacity(8 * 1024 * 1024, file);
    writeln!(writer, "path,size_mb")?;

    for f in &file_info {
        writeln!(writer, "{},{}", f.path.display(), f.size as f64 / 1_048_576.0)?;
    }

    writer.flush()?;
    println!("\n\nFile map saved to {}", output_file_path);

    Ok(())
}