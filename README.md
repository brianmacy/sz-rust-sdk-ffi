# sz-rust-sdk-ffi

[![CI](https://github.com/brianmacy/sz-rust-sdk-ffi/actions/workflows/ci.yml/badge.svg)](https://github.com/brianmacy/sz-rust-sdk-ffi/actions/workflows/ci.yml)
[![Security Audit](https://github.com/brianmacy/sz-rust-sdk-ffi/actions/workflows/security.yml/badge.svg)](https://github.com/brianmacy/sz-rust-sdk-ffi/actions/workflows/security.yml)
[![Documentation](https://github.com/brianmacy/sz-rust-sdk-ffi/actions/workflows/docs.yml/badge.svg)](https://brianmacy.github.io/sz-rust-sdk-ffi/)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

Senzing low-level FFI/marshaling core: C-ABI bindgen bindings + `str`<->C marshaling helpers,
shared by [`sz-rust-sdk`](https://github.com/brianmacy/sz-rust-sdk) and
Senzing's in-tree Rust binding layer (`senzing-sys` in the `G2` product repo).

## Why this crate exists

Both consumers need to call the same Senzing C ABI. Before this crate existed, each vendored its
own copy of the bindgen output, and the two copies silently drifted. This crate factors out exactly
the parts that are safe to share:

- **`bindings`** — bindgen-generated `extern "C"` declarations for the Senzing C ABI, checked in
  and regenerated manually (the C ABI is stable; see `examples/generate_bindings.rs`).
- **`helpers`** — `str`<->C marshaling helpers (buffer ownership/free via `SzHelper_free`) and the
  error-category reads `error_category(code)` / `error_categories_json()`.
- **`logging`** (feature `ffi`) — bindgen declarations for `libSzLogging.h`, generated from the
  v5 header (Senzing 4.5.0's API plus the `Ex` registrations, getters, status returns and the
  size-prefixed `SzLogRecord.session`; read that with `helpers::log_record_session`).
- **v5 C API** (in `bindings`) — `SzEnvironment_*`, `SzSession_*`, `SzEngine_*`,
  `SzConfigManager_*`, `SzConfig_*`, `SzDiagnostic_*`, `SzProduct_*` and the error-category API
  (`SzError_getCategories`, `SzError_getCategory`). The v4 C API is gone. The internal
  `libSzPrivate.h` session-handle functions are behind the off-by-default `internal` feature.

Errors are classified at runtime by the linked libSz: `SzError_getCategory(code)` names the
category (the exception class, e.g. `SzRetryableError`) and `SzError_getCategories()` the parent
tree, so a consumer that does not know a category walks up to one it does. No consumer carries a
copy of the code table or of `szerrors.json`.

This crate intentionally does **not** define a public error/exception type. Consumers keep their
own error model and map libSz's category names onto it.

## Usage

```toml
[dependencies]
sz-rust-sdk-ffi = { git = "https://github.com/brianmacy/sz-rust-sdk-ffi", rev = "<commit-sha>" }
```

Pin `rev` to a full 40-character commit SHA, not a floating branch/tag — this crate has no
stability guarantees between commits. A `vX.Y.Z` tag on the pinned commit is provided as a
human-readable marker only.

## Regenerating bindings

```sh
cargo run --example generate_bindings
```

Requires an installed Senzing SDK (auto-detected via `SENZING_SDK_PATH`, `SENZING_DIR`, or the
standard Homebrew/Linux install locations). Regenerate after upgrading to a new Senzing SDK
version, then run `cargo fmt` and commit `src/bindings.rs`, `src/logging.rs` (`libSzLogging.h`
only) and `src/internal.rs`. The v5 bindings are generated from a G2 build's headers:

```sh
SENZING_SDK_PATH=~/dev/G2/dev/build/dist \
SENZING_PRIVATE_HEADER_DIR=~/dev/G2/dev/apps/g2 \
  cargo run --example generate_bindings && cargo fmt
```

Without `SENZING_PRIVATE_HEADER_DIR`, `src/internal.rs` is left unchanged (the run says so).

## Development

Unlike its consumers, this crate needs no live Senzing engine to build or test — the FFI
declarations resolve at a *consumer's* final-link time.

```sh
cargo test --all-features
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt -- --check
cargo deny check     # license/advisory/source policy (dev-dependency: cargo install cargo-deny)
cargo vet            # supply-chain review status (dev-dependency: cargo install cargo-vet)
```

## Consumers

- [`sz-rust-sdk`](https://github.com/brianmacy/sz-rust-sdk) — the standalone Rust SDK.
- `senzing-sys` in [`G2`](https://github.com/Senzing/G2) (`dev/apps/g2/rust/senzing-sys`) — Senzing's
  in-tree Rust binding layer (JNI, PyO3, C#).

## License

Apache-2.0
