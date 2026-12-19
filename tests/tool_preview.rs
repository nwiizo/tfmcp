use std::process::{Command, Output};

fn preview(selection: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_tfmcp"))
        .env_clear()
        .env("TFMCP_TRANSPORT", "invalid")
        .args(["--dir", "/missing-project", "mcp", "--list-tools"])
        .args(selection)
        .output()
        .expect("run tfmcp")
}

#[test]
fn preview_uses_the_registered_tools_without_starting_a_transport() {
    let output = preview(&["--toolsets", "default"]);
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty());
    let names = String::from_utf8(output.stdout).unwrap();
    assert!(names.lines().any(|name| name == "search_providers"));
    assert!(!names.lines().any(|name| name == "apply_terraform"));
    assert!(names.lines().is_sorted());

    let output = preview(&["--toolsets", "all", "--tools", "validate_terraform"]);
    assert!(output.status.success());
    assert_eq!(output.stdout, b"validate_terraform\n");
}

#[test]
fn misspelled_or_empty_selection_never_prints_a_partial_list() {
    for selection in [
        ["--toolsets", "all,regsitry"],
        ["--tools", "validate_terraform,missing_tool"],
        ["--tools", ""],
    ] {
        let output = preview(&selection);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}
