# eip55-checksummer

A small Rust command line tool that rewrites an Ethereum address with its
EIP-55 mixed-case checksum. I wrote it to understand how keccak-256 padding
works, so the hash lives in `src/keccak.rs` and there are no dependencies.

```sh
cargo run -- 0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359
```

That prints `0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359`. Several addresses
can be passed in one call:

```sh
cargo run -- 0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359 0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed
```

Add `--check` to compare an address with its expected casing instead of
rewriting it. Bad input comes back as an `AddressError` value from
`src/error.rs`. `--check` exits with 1 when any address does not match, which
makes it usable from a shell script. Tests: `cargo test`.
