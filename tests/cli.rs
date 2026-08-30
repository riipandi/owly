use std::process::Command;

#[test]
fn help_exits_successfully() {
    let output = Command::new(env!("CARGO_BIN_EXE_owly"))
        .arg("--help")
        .output()
        .expect("failed to run owly --help");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("owly"));
    assert!(stdout.contains("usage") || stdout.contains("Usage"));
}

#[test]
fn version_flag_prints_something() {
    let output = Command::new(env!("CARGO_BIN_EXE_owly"))
        .arg("--version")
        .output()
        .expect("failed to run owly --version");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("owly"));
    assert!(stdout.contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn version_subcommand_prints_something() {
    let output = Command::new(env!("CARGO_BIN_EXE_owly"))
        .arg("version")
        .output()
        .expect("failed to run owly version");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("owly"));
    assert!(stdout.contains(env!("CARGO_PKG_VERSION")));
}
