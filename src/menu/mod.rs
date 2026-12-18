#[cfg(target_os = "macos")]
pub mod muda;

#[cfg(any(target_os = "windows", target_os = "linux"))]
pub mod egui;
