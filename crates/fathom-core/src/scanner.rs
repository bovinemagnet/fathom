use std::sync::Arc;

use crate::{
    cancellation::CancellationToken,
    errors::{ScanError, ScanErrorKind, ScanFailure},
    events::{ScanEvent, ScanEventSink},
    model::{ScanId, ScanOptions, ScanResult, ScanStatus},
    traversal::TraversalContext,
};

pub fn scan_path(
    scan_id: ScanId,
    options: ScanOptions,
    cancellation: CancellationToken,
    sink: Arc<dyn ScanEventSink>,
) -> Result<ScanResult, ScanFailure> {
    if options.root_path.as_os_str().is_empty() {
        return Err(ScanFailure {
            scan_id,
            error: ScanError::new(
                options.root_path,
                ScanErrorKind::InvalidPath,
                "scan root cannot be empty",
            ),
        });
    }

    sink.emit(ScanEvent::ScanStarted {
        scan_id: scan_id.clone(),
        root_path: options.root_path.clone(),
    });

    let mut traversal =
        TraversalContext::new(scan_id.clone(), options, cancellation, Arc::clone(&sink))?;
    let mut result = traversal.run()?;

    result.status = if traversal.is_cancelled() {
        ScanStatus::Cancelled
    } else if result.errors.is_empty() {
        ScanStatus::Completed
    } else {
        ScanStatus::CompletedWithErrors
    };

    match result.status {
        ScanStatus::Cancelled => sink.emit(ScanEvent::ScanCancelled {
            scan_id,
            stats: result.stats.clone(),
        }),
        ScanStatus::Completed | ScanStatus::CompletedWithErrors => {
            sink.emit(ScanEvent::ScanCompleted {
                scan_id,
                stats: result.stats.clone(),
            })
        }
        _ => {}
    }

    Ok(result)
}
