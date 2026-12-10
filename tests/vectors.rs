use std::process::Command;

fn selector(signature: &str) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_selector"))
        .arg(signature)
        .output()
        .expect("run selector");
    assert!(output.status.success(), "selector failed for {signature}");
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

#[test]
fn erc20_view_selectors() {
    assert_eq!(selector("totalSupply()"), "0x18160ddd");
    assert_eq!(selector("decimals()"), "0x313ce567");
    assert_eq!(selector("symbol()"), "0x95d89b41");
}

#[test]
fn erc721_owner_selector() {
    assert_eq!(selector("ownerOf(uint256)"), "0x6352211e");
}
