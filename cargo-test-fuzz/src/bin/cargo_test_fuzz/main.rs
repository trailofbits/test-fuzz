use anyhow::Result;
use cargo_test_fuzz::{Object, TestFuzz, run};
use std::env;
use std::ffi::OsString;

mod transition;
use transition::cargo_test_fuzz;

pub fn main() -> Result<()> {
    env_logger::init();

    let args: Vec<_> = env::args().map(OsString::from).collect();

    cargo_test_fuzz(&args)
}

#[cfg(test)]
mod tests {
    use anyhow::Result;

    #[test]
    fn build_with_target() {
        #[allow(clippy::unwrap_used)]
        cargo_test_fuzz(&["--no-run", "target"]).unwrap();
    }

    fn cargo_test_fuzz(args: &[&str]) -> Result<()> {
        let mut cargo_test_fuzz_args = vec!["cargo-test-fuzz", "test-fuzz"];
        cargo_test_fuzz_args.extend_from_slice(args);
        super::cargo_test_fuzz(&cargo_test_fuzz_args)
    }
}
