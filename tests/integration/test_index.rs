#[test]
fn fixture_exists() {
    assert!(std::path::Path::new("tests/fixtures/rust_project/src/lib.rs").exists());
}
