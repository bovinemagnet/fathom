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
    let (_, sink) = collect_events();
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
