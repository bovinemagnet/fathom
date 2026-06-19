use std::{cmp::Reverse, env, path::PathBuf, sync::Arc};

use fathom_core::{CancellationToken, FnEventSink, NodeKind, ScanOptions, scan_path};

fn main() {
    if let Err(message) = run() {
        eprintln!("{message}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args[0] != "scan" {
        return Err("usage: cargo run -p fathom-cli -- scan <path> [--json] [--physical]".into());
    }

    let mut path: Option<PathBuf> = None;
    let mut json = false;
    let mut physical = false;
    for argument in args.into_iter().skip(1) {
        if argument == "--json" {
            json = true;
        } else if argument == "--physical" {
            physical = true;
        } else if path.is_none() {
            path = Some(PathBuf::from(argument));
        } else {
            return Err(format!("unexpected argument: {argument}"));
        }
    }

    let path = path.ok_or_else(|| "missing scan path".to_string())?;
    let options = ScanOptions {
        calculate_physical_size: physical,
        ..ScanOptions::new(path.clone())
    };
    let result = scan_path(
        "cli-scan".into(),
        options,
        CancellationToken::new(),
        Arc::new(FnEventSink::new(|_| {})),
    )
    .map_err(|failure| failure.to_string())?;

    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&result).map_err(|error| error.to_string())?
        );
        return Ok(());
    }

    let root = &result.nodes[result.root_id.0 as usize];
    let mut children: Vec<_> = root
        .children
        .iter()
        .filter_map(|child_id| result.nodes.get(child_id.0 as usize))
        .collect();
    children.sort_by_key(|node| Reverse(node.apparent_bytes));

    println!("Fathom scan summary");
    println!("Root path: {}", root.path.display());
    println!(
        "Apparent size: {}",
        format_bytes(result.stats.apparent_bytes)
    );
    if let Some(physical_bytes) = root.physical_bytes {
        println!("Physical size: {}", format_bytes(physical_bytes));
    }
    println!("File count: {}", root.file_count);
    println!("Directory count: {}", root.directory_count);
    println!("Error count: {}", result.stats.error_count);
    println!();
    println!("Largest immediate children:");
    for node in children.into_iter().take(20) {
        let kind = match node.kind {
            NodeKind::Directory => "dir",
            NodeKind::File => "file",
            NodeKind::Symlink => "symlink",
            _ => "other",
        };
        println!(
            "- {:<32} {:>10} {:>8}",
            node.name,
            format_bytes(node.apparent_bytes),
            kind
        );
    }

    Ok(())
}

fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit_index = 0;
    while value >= 1024.0 && unit_index < UNITS.len() - 1 {
        value /= 1024.0;
        unit_index += 1;
    }

    if unit_index == 0 {
        format!("{} {}", bytes, UNITS[unit_index])
    } else {
        format!("{value:.1} {}", UNITS[unit_index])
    }
}
