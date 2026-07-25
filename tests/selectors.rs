use std::process::Command;

fn run(args: &[&str]) -> (i32, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_selector"))
        .args(args)
        .output()
        .expect("run selector");
    let code = output.status.code().unwrap_or(-1);
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    (code, stdout, stderr)
}

#[test]
fn transfer_selector_matches_ethereum() {
    let (code, stdout, _) = run(&["transfer(address,uint256)"]);
    assert_eq!(code, 0);
    assert_eq!(stdout, "0xa9059cbb");
}

#[test]
fn approve_selector_matches_ethereum() {
    let (code, stdout, _) = run(&["approve(address,uint256)"]);
    assert_eq!(code, 0);
    assert_eq!(stdout, "0x095ea7b3");
}

#[test]
fn balance_of_selector_matches_ethereum() {
    let (code, stdout, _) = run(&["balanceOf(address)"]);
    assert_eq!(code, 0);
    assert_eq!(stdout, "0x70a08231");
}

#[test]
fn missing_signature_exits_two() {
    let (code, _, stderr) = run(&[]);
    assert_eq!(code, 2);
    assert!(stderr.contains("usage:"));
}

#[test]
fn extra_argument_exits_two() {
    let (code, _, stderr) = run(&["transfer(address,uint256)", "extra"]);
    assert_eq!(code, 2);
    assert!(stderr.contains("unexpected extra argument"));
}

#[test]
fn whitespace_is_rejected() {
    let (code, _, stderr) = run(&["transfer(address, uint256)"]);
    assert_eq!(code, 2);
    assert!(stderr.contains("whitespace"));
}

#[test]
fn help_exits_zero() {
    let (code, stdout, _) = run(&["--help"]);
    assert_eq!(code, 0);
    assert!(stdout.contains("usage:"));
}
