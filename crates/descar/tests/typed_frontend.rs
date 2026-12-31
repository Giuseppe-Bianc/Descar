use std::{fs, path::PathBuf, process::Command};

#[test]
fn frontend_aggregates_parser_and_semantic_diagnostics_once() {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("typed_frontend_recovered_input.dr");
    fs::write(&path, "main { var value: i32 = \"wrong\"").expect("the recovered frontend input should be written");

    let output = Command::new(env!("CARGO_BIN_EXE_descar"))
        .args(["check", path.to_str().expect("temporary path should be UTF-8")])
        .output()
        .expect("the descar binary should start");
    let stderr = String::from_utf8(output.stderr).expect("diagnostics should be UTF-8");

    assert_eq!(output.status.code(), Some(1), "stderr was: {stderr}");
    assert_eq!(stderr.matches("E1004").count(), 1, "parser diagnostic should appear once: {stderr}");
    assert_eq!(stderr.matches("E2002").count(), 1, "semantic diagnostic should appear once: {stderr}");
}
