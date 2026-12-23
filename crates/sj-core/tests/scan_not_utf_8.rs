//! TRACE-045 (specjutsu/changes/scan-tests-not-utf-8): a test file that is gone when the scan
//! comes to read it counts as absent.

use sj_core::testscan::read_test_file;

#[test]
fn trace_045_a_test_file_deleted_during_the_scan_counts_as_absent() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("tests")).unwrap();

    let content = read_test_file(dir.path(), "tests/a.test.ts");

    assert!(matches!(content, Ok(None)), "{content:?}");
}
