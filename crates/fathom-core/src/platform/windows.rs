pub fn is_hidden(name: &str) -> bool {
    name.starts_with('.')
}

/// Approximate physical (allocated) size by rounding the logical length up to a
/// typical NTFS cluster. This avoids an extra per-file syscall; exact on-disk
/// size (compression, sparse files) would require `GetCompressedFileSizeW`.
pub fn physical_size(metadata: &std::fs::Metadata) -> Option<u64> {
    const CLUSTER_BYTES: u64 = 4096;
    Some(
        metadata
            .len()
            .div_ceil(CLUSTER_BYTES)
            .saturating_mul(CLUSTER_BYTES),
    )
}
