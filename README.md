# base58-codec-rust

Base58 encode/decode in Rust with **zero dependencies** — library plus a small CLI.
Uses the Bitcoin alphabet (`123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz`,
which excludes `0`, `O`, `I`, `l`), the same encoding Solana addresses use.

## Usage

```sh
cargo run -- encode "Hello World!"
# 2NEpo7TZRRrLZSi2U

cargo run -- decode 2NEpo7TZRRrLZSi2U
# Hello World!

# Solana System Program address = 32 zero bytes; non-text output prints as hex
cargo run -- decode 11111111111111111111111111111111
# 0x0000000000000000000000000000000000000000000000000000000000000000

cargo run -- decode TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA
# 0x06ddf6e1d765a193d9cbe146ceeb79ac1cb485ed5f5b37913a8cf5857eff00a9
```

As a library:

```rust
let encoded = base58_codec_rust::encode(b"Hello World!");
assert_eq!(encoded, "2NEpo7TZRRrLZSi2U");
let decoded = base58_codec_rust::decode(&encoded).unwrap();
assert_eq!(decoded, b"Hello World!");
```

## Tests

```sh
cargo test
```

5 tests, covering the Bitcoin wiki vectors (`"Hello World!" -> 2NEpo7TZRRrLZSi2U`,
`"simply a long string"`, etc.), leading zero bytes becoming leading `1`s,
known Solana addresses (System Program, SPL Token program, Wrapped SOL mint —
each decoding to 32 bytes and round-tripping), rejection of characters outside
the alphabet, and a round-trip over all 256 byte values.

## Limitations

- Plain Base58 only — **no Base58Check** (no version byte / double-SHA256 checksum),
  so it does not validate Bitcoin addresses.
- The CLI encodes a single text argument; there is no file/stdin mode and no
  hex-input mode (the library works on raw bytes).
- Conversion is the straightforward O(n²) digit-array algorithm; fine for
  addresses and short payloads, not tuned for megabyte inputs.
- `decode` prints text when the result is printable UTF-8, otherwise `0x`-hex.

## License

MIT — see [LICENSE](LICENSE).
