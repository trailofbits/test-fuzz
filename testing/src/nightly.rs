use std::process::{Command, Stdio};

/// Returns true if the current toolchain is nightly.
#[must_use]
pub fn is_nightly() -> bool {
    #[allow(clippy::disallowed_methods, reason = "runs `rustc`")]
    Command::new("rustc")
        .args(["-Z", "help"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap()
        .success()
}
