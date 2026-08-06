# keccak-selector

Compute Ethereum-style 4-byte function selectors without pulling a crypto crate. Keccak-256 is implemented in-tree with Rust's standard library.

## What it does
- Takes an ABI signature like `transfer(address,uint256)`.
- Normalizes nothing: the exact bytes you pass are hashed.
- Prints the first four bytes of Keccak-256 as lowercase hex.
- Exits 2 on missing or extra arguments, and on signatures containing whitespace.
- Keeps `[dependencies]` empty; no build script.

## Usage
```sh
cargo run --quiet -- transfer(address,uint256)
# 0xa9059cbb
```
With a local checkout:
```sh
git clone https://github.com/ikulyaskazka/keccak-selector
cd keccak-selector
cargo run --quiet -- approve(address,uint256)
```

## Notes
- This uses original Keccak padding (0x01), not SHA3's 0x06.
- Signatures are not canonicalized; `transfer(address, uint256)` with a space is rejected.
- Tuple and array signatures are hashed as written; no ABI parser is involved.
- Output is always lowercase, including the `0x` prefix.
- The binary is named `selector`.

## Layout
- `src/keccak.rs` — Keccak-f[1600], absorb/squeeze, 32-byte digest.
- `src/main.rs` — argument handling and selector formatting.
- `tests/selectors.rs` — known selector vectors and CLI exit checks.

## Tests
```sh
cargo test
```
`cargo check --all-targets` is also clean.
