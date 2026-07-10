mod keccak;

use std::env;
use std::process::ExitCode;

fn selector_bytes(signature: &str) -> [u8; 4] {
    let hash = keccak::keccak256(signature.as_bytes());
    [hash[0], hash[1], hash[2], hash[3]]
}

fn selector_hex(signature: &str) -> String {
    let bytes = selector_bytes(signature);
    format!("0x{:02x}{:02x}{:02x}{:02x}", bytes[0], bytes[1], bytes[2], bytes[3])
}

fn usage(program: &str) -> String {
    format!("usage: {program} <signature>\nexample: {program} transfer(address,uint256)\nprints the 4-byte Keccak-256 selector for an ABI signature")
}

fn main() -> ExitCode {
    let mut args = env::args();
    let program = args.next().unwrap_or_else(|| "selector".to_string());
    let signature = match args.next() {
        Some(value) => value,
        None => {
            eprintln!("{}", usage(&program));
            return ExitCode::from(2);
        }
    };

    if signature == "-h" || signature == "--help" {
        println!("{}", usage(&program));
        return ExitCode::SUCCESS;
    }

    if signature.is_empty() {
        eprintln!("signature must not be empty");
        return ExitCode::from(2);
    }

    if signature.chars().any(|ch| ch.is_whitespace()) {
        eprintln!("signature must not contain whitespace");
        return ExitCode::from(2);
    }

    if args.next().is_some() {
        eprintln!("unexpected extra argument\n{}", usage(&program));
        return ExitCode::from(2);
    }

    println!("{}", selector_hex(&signature));
    ExitCode::SUCCESS
}
