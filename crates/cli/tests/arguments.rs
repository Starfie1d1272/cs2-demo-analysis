#[cfg(unix)]
#[test]
fn non_utf8_argument_is_structured_invalid_argument() {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt, process::Command};
    let output = Command::new(env!("CARGO_BIN_EXE_dak"))
        .args([
            OsStr::new("inspect"),
            OsStr::from_bytes(b"\xff"),
            OsStr::new("--json"),
        ])
        .output()
        .expect("execute native CLI");
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stderr.is_empty());
    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["code"], "INVALID_ARGUMENT");
}
