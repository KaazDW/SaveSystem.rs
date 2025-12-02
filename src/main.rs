use indicatif::{ProgressBar, ProgressStyle};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::time::Instant;
use walkdir::WalkDir;

#[derive(Debug, Serialize, Deserialize)]
struct Config {
    destination: String,
    sources: Vec<String>,
}

fn main() {
    println!("=== Windows Backup Program ===\n");

    let config = match load_config("config.json") {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("❌ Error reading config.json file: {}", e);
            eprintln!("Make sure the file exists and is in the correct format.");
            std::process::exit(1);
        }
    };

    println!("📂 Destination: {}", config.destination);
    println!("📁 Sources to backup:");
    let mut stop = false;
    for source in &config.sources {
        if !Path::new(source).exists() {
            eprintln!("⚠️  Warning: The path '{}' does not exist!", source);
            stop = true;
        } else { println!("   - {}", source) };
    }
    if stop {
        eprintln!("\n❌ Please correct the source paths before continuing.");
        std::process::exit(1);
    }
    println!();

    let destination_name = Path::new(&config.destination) + Instant::now().format("/Sauvegarde_%Y%m%d_%H%M%S").to_string();
    if let Err(e) = fs::create_dir_all(&destination_name) {
        eprintln!("❌ Unable to create destination folder: {}", e);
        std::process::exit(1);
    }

    println!("🔍 Analyzing files to copy...");
    let (total_files, total_size) = count_files_and_size(&config.sources);
    
    if total_files == 0 {
        println!("✅ No files to backup.");
        return;
    }

    println!("\n📊 === BACKUP SUMMARY ===");
    println!("📁 Number of files: {}", total_files);
    println!("💾 Total size: {}", format_size(total_size));
    
    let estimated_seconds = (total_size as f64) / (50.0 * (1024.0 * 1024.0));
    println!("⏱️  Estimated time: {}", format_duration(estimated_seconds));
    println!("📂 Destination: {}\n", config.destination);
    
    println!("⚠️  Existing files will be automatically replaced.");
    println!("\n▶️  Press ENTER to start the backup...");
    
    println!("\n🚀 Starting backup...\n");

    let pb = ProgressBar::new(total_files);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} files ({percent}%) | ETA: {eta}")
            .unwrap()
            .progress_chars("█▓▒░ "),
    );

    let start_time = Instant::now();
    let mut copied_files = 0;
    let mut errors = 0;

    for source in &config.sources {
        let source_path = Path::new(source);

        for entry in WalkDir::new(source_path).into_iter().filter_map(|e| e.ok()) {
            let path = entry.path();

            if path.is_file() {
                let relative_path = match path.strip_prefix(source_path) {
                    Ok(rel) => rel,
                    Err(_) => {
                        pb.inc(1);
                        errors += 1;
                        continue;
                    }
                };

                let source_name = source_path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("unknown");

                let dest_path = Path::new(&config.destination)
                    .join(source_name)
                    .join(relative_path);

                if let Some(parent) = dest_path.parent() {
                    if let Err(e) = fs::create_dir_all(parent) {
                        eprintln!("\n⚠️  Error creating folder {}: {}", parent.display(), e);
                        pb.inc(1);
                        errors += 1;
                        continue;
                    }
                }

                match fs::copy(path, &dest_path) {
                    Ok(_) => {
                        copied_files += 1;
                    }
                    Err(e) => {
                        eprintln!("\n⚠️  Copy error {}: {}", path.display(), e);
                        errors += 1;
                    }
                }

                pb.inc(1);
            }
        }
    }

    pb.finish_with_message("✅ Backup completed!");

    let duration = start_time.elapsed();
    println!("\n=== Backup Summary ===");
    println!("✅ Files copied: {}", copied_files);
    if errors > 0 {
        println!("⚠️  Errors: {}", errors);
    }
    println!("⏱️  Total time: {:.2} seconds", duration.as_secs_f64());
    println!("📂 Destination: {}", config.destination);
}

fn load_config(path: &str) -> Result<Config, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    let config: Config = serde_json::from_str(&content)?;
    Ok(config)
}

fn count_files_and_size(sources: &[String]) -> (u64, u64) {
    let mut count = 0;
    let mut total_size = 0;
    
    for source in sources {
        let path = Path::new(source);
        if path.exists() {
            for entry in WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
                if entry.path().is_file() {
                    count += 1;
                    if let Ok(metadata) = entry.metadata() {
                        total_size += metadata.len();
                    }
                }
            }
        }
    }
    
    (count, total_size)
}

fn format_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;
    
    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} bytes", bytes)
    }
}

fn format_duration(seconds: f64) -> String {
    if seconds < 60.0 {
        format!("{:.0} seconds", seconds)
    } else if seconds < 3600.0 {
        let minutes = (seconds / 60.0).floor();
        let secs = (seconds % 60.0).floor();
        format!("{:.0} min {:.0} sec", minutes, secs)
    } else {
        let hours = (seconds / 3600.0).floor();
        let minutes = ((seconds % 3600.0) / 60.0).floor();
        format!("{:.0}h {:.0}min", hours, minutes)
    }
}
