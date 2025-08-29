use rayon::prelude::*;
use std::fs::OpenOptions;
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use walkdir::WalkDir;

fn main() {
    // Set the root directory you want to scan. On Windows, "C:\"
    let root = r"C:\";

    // Use WalkDir and stream entries into a parallel iterator with par_bridge.
    // Filter to include only files and directly gather their sizes.
    let mut file_info: Vec<(PathBuf, f64)> = WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_map(Result::ok)
        .par_bridge()
        .filter_map(|entry| {
            let ftype = entry.file_type();
            if ftype.is_file() {
                let path = entry.into_path();
                let metadata = std::fs::metadata(&path).ok()?;
                let size_in_mb = metadata.len() as f64 / (1024.0 * 1024.0);
                Some((path, size_in_mb))
            } else {
                None
            }
        })
        .collect();

    // Sort files by size descending.
    file_info.par_sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

    // Print the top 10 largest files
    println!("Top 10 Largest Files:");
    for (path, size) in file_info.iter().take(10) {
        println!("{:?} - {:.2} MB", path.display(), size);
    }

    // Save all files and sizes to a CSV file
    let output_file_path = "file_map.csv";
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(output_file_path)
        .expect("Could not create output file");

    let mut writer = BufWriter::new(file);
    writeln!(writer, "path,size_mb").expect("Failed to write header");

    for (path, size) in &file_info {
        writeln!(writer, "{},{}", path.display(), size).expect("Failed to write file info");
    }

    println!("\n\nFile map saved to {}", output_file_path);
}
