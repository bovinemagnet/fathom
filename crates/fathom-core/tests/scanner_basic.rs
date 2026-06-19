use std::{
    fs,
    sync::{Arc, Mutex},
};

use fathom_core::{
    CancellationToken, FnEventSink, NodeKind, NodeScanState, ScanEvent, ScanOptions, ScanStatus,
    scan_path,
};
use tempfile::tempdir;

fn collect_events() -> (
    Arc<Mutex<Vec<ScanEvent>>>,
    Arc<FnEventSink<impl Fn(ScanEvent) + Send + Sync>>,
) {
    let events = Arc::new(Mutex::new(Vec::new()));
    let sink_events = Arc::clone(&events);
    let sink = Arc::new(FnEventSink::new(move |event| {
        sink_events.lock().unwrap().push(event);
    }));
    (events, sink)
}

#[test]
fn scans_empty_directory() {
    let root = tempdir().unwrap();
    let (_, sink) = collect_events();
    let result = scan_path(
        "scan-empty".into(),
        ScanOptions::new(root.path().to_path_buf()),
        CancellationToken::new(),
        sink,
    )
    .unwrap();

    assert_eq!(result.status, ScanStatus::Completed);
    assert_eq!(result.stats.directories_scanned, 1);
    assert_eq!(result.stats.files_scanned, 0);
    assert_eq!(result.nodes.len(), 1);
    assert_eq!(result.nodes[0].kind, NodeKind::Directory);
    assert_eq!(result.nodes[0].scan_state, NodeScanState::Complete);
}

#[test]
fn scans_single_file() {
    let root = tempdir().unwrap();
    let file_path = root.path().join("hello.txt");
    fs::write(&file_path, b"hello world").unwrap();

    let (_, sink) = collect_events();
    let result = scan_path(
        "scan-file".into(),
        ScanOptions::new(root.path().to_path_buf()),
        CancellationToken::new(),
        sink,
    )
    .unwrap();

    assert_eq!(result.stats.files_scanned, 1);
    assert_eq!(result.stats.apparent_bytes, 11);
    let root_node = &result.nodes[result.root_id.0 as usize];
    assert_eq!(root_node.file_count, 1);
    assert_eq!(root_node.apparent_bytes, 11);
}

#[test]
fn aggregates_nested_directories() {
    let root = tempdir().unwrap();
    let nested = root.path().join("nested");
    fs::create_dir(&nested).unwrap();
    fs::write(nested.join("a.bin"), vec![0_u8; 10]).unwrap();
    fs::write(root.path().join("b.bin"), vec![0_u8; 5]).unwrap();

    let (_, sink) = collect_events();
    let result = scan_path(
        "scan-nested".into(),
        ScanOptions::new(root.path().to_path_buf()),
        CancellationToken::new(),
        sink,
    )
    .unwrap();

    let root_node = &result.nodes[result.root_id.0 as usize];
    assert_eq!(root_node.file_count, 2);
    assert_eq!(root_node.directory_count, 1);
    assert_eq!(root_node.apparent_bytes, 15);
    assert_eq!(result.stats.apparent_bytes, 15);
}

#[test]
fn reports_cancellation_and_keeps_partial_results() {
    let root = tempdir().unwrap();
    for index in 0..20 {
        fs::write(
            root.path().join(format!("file-{index}.txt")),
            vec![1_u8; 1024],
        )
        .unwrap();
    }

    let cancellation = CancellationToken::new();
    let token = cancellation.clone();
    let sink = Arc::new(FnEventSink::new(move |event| {
        if matches!(event, ScanEvent::NodeDiscovered { .. }) {
            token.cancel();
        }
    }));

    let result = scan_path(
        "scan-cancelled".into(),
        ScanOptions::new(root.path().to_path_buf()),
        cancellation,
        sink,
    )
    .unwrap();

    assert_eq!(result.status, ScanStatus::Cancelled);
    assert!(!result.nodes.is_empty());
    assert!(result.stats.files_scanned < 20);
}

#[test]
fn stay_on_same_filesystem_keeps_same_device_entries() {
    let root = tempdir().unwrap();
    let nested = root.path().join("nested");
    fs::create_dir(&nested).unwrap();
    fs::write(nested.join("a.bin"), vec![0_u8; 10]).unwrap();
    fs::write(root.path().join("b.bin"), vec![0_u8; 5]).unwrap();

    let mut options = ScanOptions::new(root.path().to_path_buf());
    options.stay_on_same_filesystem = true;

    let (_, sink) = collect_events();
    let result = scan_path(
        "scan-same-fs".into(),
        options,
        CancellationToken::new(),
        sink,
    )
    .unwrap();

    // Everything is on one filesystem, so enabling the option must not drop entries.
    let root_node = &result.nodes[result.root_id.0 as usize];
    assert_eq!(root_node.file_count, 2);
    assert_eq!(root_node.directory_count, 1);
    assert_eq!(root_node.apparent_bytes, 15);
}

#[test]
fn physical_size_is_absent_when_not_requested() {
    let root = tempdir().unwrap();
    fs::write(root.path().join("file.bin"), vec![0_u8; 4096]).unwrap();

    let (_, sink) = collect_events();
    let result = scan_path(
        "scan-no-physical".into(),
        ScanOptions::new(root.path().to_path_buf()),
        CancellationToken::new(),
        sink,
    )
    .unwrap();

    assert!(
        result
            .nodes
            .iter()
            .all(|node| node.physical_bytes.is_none()),
        "physical_bytes must stay None when calculate_physical_size is false"
    );
}

#[test]
fn physical_size_is_computed_and_aggregated_when_requested() {
    let root = tempdir().unwrap();
    let nested = root.path().join("nested");
    fs::create_dir(&nested).unwrap();
    fs::write(root.path().join("a.bin"), vec![0_u8; 200_000]).unwrap();
    fs::write(nested.join("b.bin"), vec![0_u8; 50_000]).unwrap();

    let mut options = ScanOptions::new(root.path().to_path_buf());
    options.calculate_physical_size = true;

    let (_, sink) = collect_events();
    let result = scan_path(
        "scan-physical".into(),
        options,
        CancellationToken::new(),
        sink,
    )
    .unwrap();

    let files_physical: u64 = result
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::File)
        .map(|node| node.physical_bytes.expect("file should have physical size"))
        .sum();
    assert!(
        files_physical > 0,
        "non-empty files must report physical size"
    );

    // The root's physical size must equal the sum of every file's physical size,
    // i.e. it aggregates correctly through the nested directory.
    let root_node = &result.nodes[result.root_id.0 as usize];
    assert_eq!(root_node.physical_bytes, Some(files_physical));
}

#[cfg(unix)]
#[test]
fn does_not_follow_symlinks_by_default() {
    use std::os::unix::fs::symlink;

    let root = tempdir().unwrap();
    let target = root.path().join("target.txt");
    fs::write(&target, vec![0_u8; 42]).unwrap();
    symlink(&target, root.path().join("target-link")).unwrap();

    let (_, sink) = collect_events();
    let result = scan_path(
        "scan-symlink".into(),
        ScanOptions::new(root.path().to_path_buf()),
        CancellationToken::new(),
        sink,
    )
    .unwrap();

    let link_node = result
        .nodes
        .iter()
        .find(|node| node.name == "target-link")
        .expect("symlink node should exist");
    assert_eq!(link_node.kind, NodeKind::Symlink);
    assert_eq!(link_node.apparent_bytes, 0);
    assert_eq!(result.stats.files_scanned, 1);
}

#[test]
fn scans_deeply_nested_tree_without_exhausting_handles() {
    // A path deeper than a typical open-file-descriptor soft limit (256 on
    // macOS). The scanner must release each directory handle before descending,
    // so this completes regardless of the fd limit, and sizes aggregate up the
    // whole chain. Single-character components keep the path under PATH_MAX.
    const DEPTH: usize = 256;
    let root = tempdir().unwrap();

    let mut current = root.path().to_path_buf();
    for _ in 0..DEPTH {
        current = current.join("a");
    }
    fs::create_dir_all(&current).unwrap();
    fs::write(current.join("leaf.bin"), vec![0_u8; 64]).unwrap();

    let (_, sink) = collect_events();
    let result = scan_path(
        "scan-deep".into(),
        ScanOptions::new(root.path().to_path_buf()),
        CancellationToken::new(),
        sink,
    )
    .unwrap();

    assert_eq!(result.status, ScanStatus::Completed);
    let root_node = &result.nodes[result.root_id.0 as usize];
    assert_eq!(root_node.apparent_bytes, 64);
    assert_eq!(root_node.file_count, 1);
    assert_eq!(root_node.directory_count, DEPTH as u64);
}

#[test]
fn respects_max_depth() {
    let root = tempdir().unwrap();
    let level_one = root.path().join("one");
    let level_two = level_one.join("two");
    fs::create_dir_all(&level_two).unwrap();
    fs::write(level_one.join("shallow.bin"), vec![0_u8; 10]).unwrap();
    fs::write(level_two.join("deep.bin"), vec![0_u8; 100]).unwrap();

    let mut options = ScanOptions::new(root.path().to_path_buf());
    options.max_depth = Some(1);

    let (_, sink) = collect_events();
    let result = scan_path("scan-depth".into(), options, CancellationToken::new(), sink).unwrap();

    // With max_depth = 1 the root is listed and "one" is discovered, but the
    // scan does not descend into "one", so neither shallow.bin nor deep.bin is
    // read. "one" is still counted as a child directory of the root.
    let root_node = &result.nodes[result.root_id.0 as usize];
    assert_eq!(result.status, ScanStatus::Completed);
    assert!(
        !result.nodes.iter().any(|node| node.name == "deep.bin"),
        "max_depth must stop descent before the deep file"
    );
    assert_eq!(root_node.directory_count, 1);
}

#[cfg(unix)]
#[test]
fn following_a_broken_symlink_records_error_without_aborting() {
    use std::os::unix::fs::symlink;

    let root = tempdir().unwrap();
    fs::write(root.path().join("real.txt"), vec![0_u8; 8]).unwrap();
    symlink(
        root.path().join("does-not-exist"),
        root.path().join("dangling"),
    )
    .unwrap();

    let mut options = ScanOptions::new(root.path().to_path_buf());
    options.follow_symlinks = true;

    let (_, sink) = collect_events();
    let result = scan_path(
        "scan-broken".into(),
        options,
        CancellationToken::new(),
        sink,
    )
    .unwrap();

    // The unreadable symlink target must not abort the scan: the real file is
    // still counted and the failure is reported.
    assert_eq!(result.status, ScanStatus::CompletedWithErrors);
    assert_eq!(result.stats.files_scanned, 1);
    assert!(!result.errors.is_empty());
}
