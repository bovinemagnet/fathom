use std::{fmt, io, path::PathBuf};

use serde::{Deserialize, Serialize};

use crate::model::ScanId;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ScanErrorKind {
    PermissionDenied,
    NotFound,
    InvalidPath,
    TooManyOpenFiles,
    LoopDetected,
    MetadataUnavailable,
    Io,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScanError {
    pub path: PathBuf,
    pub kind: ScanErrorKind,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanFailure {
    pub scan_id: ScanId,
    pub error: ScanError,
}

impl ScanError {
    pub fn new(path: PathBuf, kind: ScanErrorKind, message: impl Into<String>) -> Self {
        Self {
            path,
            kind,
            message: message.into(),
        }
    }
}

impl fmt::Display for ScanFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.error.message)
    }
}

impl std::error::Error for ScanFailure {}

pub fn map_io_error(path: PathBuf, error: &io::Error) -> ScanError {
    let kind = match error.kind() {
        io::ErrorKind::PermissionDenied => ScanErrorKind::PermissionDenied,
        io::ErrorKind::NotFound => ScanErrorKind::NotFound,
        io::ErrorKind::InvalidInput => ScanErrorKind::InvalidPath,
        io::ErrorKind::TooManyLinks => ScanErrorKind::LoopDetected,
        io::ErrorKind::WouldBlock => ScanErrorKind::MetadataUnavailable,
        _ => ScanErrorKind::Io,
    };

    ScanError::new(path, kind, error.to_string())
}
