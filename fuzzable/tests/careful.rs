#[test_fuzz::test_fuzz]
fn target(x: bool) {
    assert!(!x || !cfg!(careful));
}

#[test]
fn test() {
    target(false);
}
