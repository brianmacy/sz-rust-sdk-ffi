//! `sz-rust-sdk-ffi` — Senzing low-level FFI/marshaling core.
//!
//! Shared by [`sz-rust-sdk`](https://github.com/brianmacy/sz-rust-sdk) and Senzing's in-tree Rust
//! binding layer (`senzing-sys` in the `G2` repo), so the raw C-ABI bindings and marshaling
//! helpers have exactly one source instead of two independently-drifting vendored copies.
//!
//! ## What this crate is
//! - [`bindings`] (feature `ffi`, default-on) — bindgen-generated `extern "C"` declarations for the
//!   Senzing C ABI (checked in, regenerated manually via `cargo run --example generate_bindings`).
//!   It carries both the v4 families and the v5 session-handle C API: `SzEnvironment_*` (process
//!   tier), `SzSession_*` (one per repository), `SzEngine_*`, `SzConfigManager_*`, and the
//!   transitional `_V5` forms in `SzConfig_`, `SzDiagnostic_` and `SzProduct_` (bound as named;
//!   the suffix goes when the v4 families are removed).
//! - [`helpers`] (feature `ffi`, default-on) — `str`<->C marshaling helpers (buffer ownership/free
//!   via `SzHelper_free`) and the size-checked `SzLogRecord.session` read.
//! - [`logging`] (feature `ffi`) — bindgen declarations for `libSzLogging.h` (SzLogging callbacks,
//!   levels, formats, default output). `SzLogRecord.session` (v5) is size-prefixed: read it with
//!   [`helpers::log_record_session`], never directly.
//! - `internal` (feature `internal`, off by default) — the v5 forms of the internal
//!   `libSzPrivate.h`.
//! - [`codegen`] (feature `codegen`) — a build-time helper that turns a `szerrors.json` file into
//!   generated Rust source for an `SzErrorCategory` enum + `classify(code)` taxonomy. Each
//!   consumer supplies its own `szerrors.json` path (they may legitimately track different Senzing
//!   versions) and compiles its own copy of the generated enum — only the *generation logic* is
//!   shared, not a single runtime type.
//!
//! A build-dependency consumer that only needs `codegen` (a build.rs generating the error
//! taxonomy) should depend with `default-features = false, features = ["codegen"]` to avoid
//! compiling `ffi` at all -- see the `ffi` feature's doc comment in `Cargo.toml` for why this
//! matters on Windows.
//!
//! ## What this crate is NOT
//! It does not define a public error/exception type. Consumers keep their own error model
//! (`senzing-sys::SzError` in G2, `sz_rust_sdk::error::SzError` in the Rust SDK) and build it on
//! top of the classification this crate's codegen produces.

#[cfg(feature = "ffi")]
// Generated code: silence the lints bindgen output trips (it's not hand-written).
#[allow(
    clippy::all,
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    rustdoc::broken_intra_doc_links,
    rustdoc::invalid_html_tags
)]
pub mod bindings;

#[cfg(feature = "ffi")]
pub mod helpers;

/// bindgen-generated declarations for `libSzLogging.h` (feature `ffi`): callback registration,
/// unregistration, levels, the default formatter and the default output.
///
/// Generated from the v5 header (G2 `bem_multi_repo_v5`), which adds the `Ex` registrations,
/// release hooks, getters, status returns and `SzLogRecord.session` to the 4.5.0 API. A declared
/// symbol missing from the linked libSz can break linking (notably on Windows), so this module
/// expects a v5 libSz. Kept in its own module because its
/// `SzLogLevel` / `SzLogFormat` / `SzLogCallback` names would clash with consumer types of the
/// same names. Regenerated with the rest by `cargo run --example generate_bindings`.
#[cfg(feature = "ffi")]
// Generated code: silence the lints bindgen output trips (it's not hand-written).
#[allow(
    clippy::all,
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    rustdoc::broken_intra_doc_links
)]
pub mod logging;

/// bindgen-generated declarations for the v5 session-handle forms of `libSzPrivate.h` (feature
/// `internal`, off by default): `Szinternal_*_V5`, `Szinternal_getFeatureByRef`,
/// `Szinternal_openSessionCount` and `Szinternal_splitSettings`.
///
/// INTERNAL and UNSUPPORTED: `libSzPrivate.h` is not shipped in an SDK install. These exist for
/// Senzing's own test harnesses and bindings; an SDK must not depend on them.
#[cfg(feature = "internal")]
// Generated code: silence the lints bindgen output trips (it's not hand-written).
#[allow(
    clippy::all,
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    rustdoc::broken_intra_doc_links,
    rustdoc::invalid_html_tags
)]
pub mod internal;

#[cfg(feature = "codegen")]
pub mod codegen;
