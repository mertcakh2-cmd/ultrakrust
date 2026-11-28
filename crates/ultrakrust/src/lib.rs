//! Shared entry points for desktop and Android.

include!("main.rs");

/// Android GameActivity entry point.
#[cfg(target_os = "android")]
#[bevy_main]
pub fn main() {
    run();
}
