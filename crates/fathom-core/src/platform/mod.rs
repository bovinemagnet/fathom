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
