# courier-prime-rs

[![Version](https://img.shields.io/badge/version-0.1.0-f5b700.svg)](https://github.com/smearor/courier-prime-rs)
[![Rust Edition](https://img.shields.io/badge/rust-2024-00a1e4.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![License](https://img.shields.io/badge/license-MIT-04e762.svg)](LICENSE)
[![Font](https://img.shields.io/badge/font-OFL-dc0073.svg)](crates/courier-prime/assets/FONT-LICENSE.txt)

The [Courier Prime](https://github.com/quoteunquoteapps/CourierPrime) typeface as embedded font assets for the
Smearor ecosystem — compiled into the binary, ready for fontconfig
registration via `smearor-commons-font`.

## Usage

```toml
[dependencies]
courier-prime = { git = "https://github.com/smearor/courier-prime-rs", features = ["all"] }
```

```rust
courier_prime::COURIER_PRIME.install_app("my-app");
```

Or a hand-picked set:

```rust
courier_prime::COURIER_PRIME_REGULAR.install(&dir);
```

## Variants

| Feature | Constant | File |
|---|---|---|
| `bold` | `COURIER_PRIME_BOLD` | `CourierPrime-Bold.ttf` |
| `bold-italic` | `COURIER_PRIME_BOLD_ITALIC` | `CourierPrime-BoldItalic.ttf` |
| `italic` | `COURIER_PRIME_ITALIC` | `CourierPrime-Italic.ttf` |
| `regular` | `COURIER_PRIME_REGULAR` | `CourierPrime-Regular.ttf` |
| `all` | `COURIER_PRIME` (`EmbeddedFonts`) | the whole set |

## License

- Crate source: [MIT](LICENSE)
- Courier Prime font files: [SIL Open Font License 1.1](crates/courier-prime/assets/FONT-LICENSE.txt),
  upstream at <https://github.com/quoteunquoteapps/CourierPrime>
