use predicates::prelude::*;
use std::process::{Command, Stdio};
use testing::{LoggedAssert, fuzzable, retry};

const MAX_TOTAL_TIME: &str = "60";

#[test]
fn careful() {
    if !is_nightly() {
        fuzzable::test_fuzz("careful", "target")
            .unwrap()
            .args(["--careful", "--no-run"])
            .logged_assert()
            .failure()
            .stderr(predicate::str::contains(
                "`--careful` requires a nightly toolchain",
            ));
        return;
    }

    fuzzable::test("careful", "test")
        .unwrap()
        .logged_assert()
        .success();

    for use_careful in [false, true] {
        let mut args = vec![
            "--exit-code",
            "--run-until-crash",
            "--max-total-time",
            MAX_TOTAL_TIME,
        ];
        let code = if use_careful {
            args.push("--careful");
            1
        } else {
            0
        };
        retry(3, || {
            fuzzable::test_fuzz("careful", "target")
                .unwrap()
                .args(&args)
                .logged_assert()
                .try_code(predicate::eq(code))
        })
        .unwrap();
        if use_careful {
            fuzzable::test_fuzz("careful", "target")
                .unwrap()
                .args(["--replay=crashes", "--careful"])
                .logged_assert()
                .success()
                .stdout(predicate::str::contains(
                    "assertion failed: !x || !cfg!(careful)",
                ));
        }
    }
}

#[test]
fn careful_conflicts_with_coverage() {
    fuzzable::test_fuzz("careful", "target")
        .unwrap()
        .args(["--careful", "--coverage=corpus"])
        .logged_assert()
        .failure()
        .stderr(predicate::str::contains(
            "the argument '--careful' cannot be used with '--coverage <OBJECT>'",
        ));
}

fn is_nightly() -> bool {
    #[allow(clippy::disallowed_methods, reason = "runs `rustc`")]
    Command::new("rustc")
        .args(["-Z", "help"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap()
        .success()
}
