#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "windows")]
pub mod windows;

pub fn is_hidden(name: &str) -> bool {
    #[cfg(target_os = "windows")]
    {
        return windows::is_hidden(name);
    }
    #[cfg(target_os = "macos")]
    {
        return macos::is_hidden(name);
    }
    #[cfg(target_os = "linux")]
    {
        return linux::is_hidden(name);
    }
    #[allow(unreachable_code)]
    name.starts_with('.')
}

/// Physical (allocated-on-disk) size for a single entry, or `None` when the
/// platform cannot report it. Aggregated by the traversal into directory totals.
pub fn physical_size(metadata: &std::fs::Metadata) -> Option<u64> {
    #[cfg(target_os = "windows")]
    {
        return windows::physical_size(metadata);
    }
    #[cfg(target_os = "macos")]
    {
        return macos::physical_size(metadata);
    }
    #[cfg(target_os = "linux")]
    {
        return linux::physical_size(metadata);
    }
    #[allow(unreachable_code)]
    {
        let _ = metadata;
        None
    }
}
