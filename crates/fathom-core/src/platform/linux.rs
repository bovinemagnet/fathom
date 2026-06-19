pub fn is_hidden(name: &str) -> bool {
    name.starts_with('.')
}

/// Physical (allocated) size on disk, derived from the 512-byte block count
/// reported by `stat`. This reflects sparse files and filesystem allocation,
/// and comes from the same metadata already read during traversal.
pub fn physical_size(metadata: &std::fs::Metadata) -> Option<u64> {
    use std::os::unix::fs::MetadataExt;
    Some(metadata.blocks().saturating_mul(512))
}
