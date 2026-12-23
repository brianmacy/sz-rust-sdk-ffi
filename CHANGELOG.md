# Changelog

All notable changes to this crate are documented here.

## [Unreleased]

- New: `SzEngine_deleteRecordWithVersion(session, dataSourceCode, recordID, sourceSysVersion, flags)` (G2 GDEV-5076).
  Needs a libSz built at or after GDEV-5076.
- Breaking: `SzEnvironment_init(instanceName, runtimeSettings)` has no `verbose` parameter (G2
  GDEV-5157: V5 logging is decided by SzLogging alone; raise the level with `SzLogging_setLogLevel`).
  Needs a libSz built at or after GDEV-5157.

The v4 C API is gone and the v5 names are final (G2 Task 16d, Rulings R95/R96):
- `bindings` is regenerated from the v5 headers only: the v4 `libSz.h` and `libSzConfigMgr.h`
  families, the no-handle `SzConfig_`/`SzDiagnostic_`/`SzProduct_` forms, `Sz_setBundleArchive*`,
  `SzDiagnostic_getFeatureByRef`, the `_helper` wrappers and their result structs are removed. The
  `_V5` suffixes are dropped: `SzConfig_create`, `SzDiagnostic_getRepositoryInfo`,
  `SzProduct_getVersion` etc. now name the session-handle / result-struct forms.
- `internal` binds the session-handle `Szinternal_*` functions under their plain names.
- New: `SzError_getCategories` / `SzError_getCategory` (`libSzError.h`) and the safe reads
  `helpers::error_category(code)` and `helpers::error_categories_json()`. Consumers map errors by
  the category name libSz returns, walking `parent` up for a category they do not know.
- Removed: the `codegen` feature and module (`generate_error_taxonomy`, the generated `CODES` table
  and `SzErrorCategory` enum) and the `serde_json` dependency. Nothing in G2's in-tree layer or
  sz-rust-sdk needs a code table any more. sz-kotlin-sdk's `native/build.rs` still calls it at its
  current pin and moves to the category API when it next bumps this crate.
- Breaking: every consumer needs a v5 libSz built at or after G2 Task 16d.

v5 session-handle C API (G2 `bem_multi_repo_v5`), bound as named (Ruling R73: the transitional
`_V5` suffixes stay until the v4 families are removed, in G2 and here together):
- `bindings` adds `libSzEnvironment.h` (`SzEnvironment_*`, the process tier), `libSzSession.h`
  (`SzSession_*`, `SzSessionHandle`), `libSzEngine.h` (`SzEngine_*`, `SzExportHandle`),
  `libSzConfigManager.h` (`SzConfigManager_*`) and the `_V5` forms in `libSzConfig.h`,
  `libSzDiagnostic.h` and `libSzProduct.h`. The v4 declarations are unchanged and stay while G2
  exports them. Regenerating also picked up `Sz_setBundleArchive*` and
  `SzDiagnostic_getFeatureByRef`.
- `logging` is regenerated from the v5 header: `SzLogging_registerCallbackEx`,
  `_setDefaultCallbackEx`, the getters, the `int` status returns, and `SzLogRecord` with its
  appended `session` field. `helpers::log_record_session` reads that field only when the record's
  `size` covers it (Ruling R14), so a record from an older libSz is never over-read. A null
  record returns `None`.
- New `internal` feature (off by default): the v5 forms of the internal `libSzPrivate.h`
  (`Szinternal_*_V5`, `Szinternal_getFeatureByRef`, `Szinternal_openSessionCount`,
  `Szinternal_splitSettings`), generated when `SENZING_PRIVATE_HEADER_DIR` names a G2
  `dev/apps/g2` (the header is not shipped in an SDK install).
- Breaking for consumers of the logging module: these declarations need a v5 libSz. The generated
  header line and the generator docs now say the logging bindings come from the header of the libSz
  the SDK links (v5), not from a released 4.x header.

Added the `logging` module (feature `ffi`): bindgen declarations for `libSzLogging.h` as released
in Senzing 4.5.0 (`SzLogging_registerCallback`, `_registerCallbackWithFormat`,
`_registerThreadLocalCallback`, `_setDefaultCallback`, `_unregisterCallback`, `_setLogLevel`,
`_getLogLevel`, `_setDefaultFormatter`, `_setDefaultOutput`, plus the `SzLogLevel`,
`SzLogOutputType`, `SzLogFormat` and `SzLogCallback` types). These nine functions are unchanged
since Senzing 4.3.0. Only released symbols are declared; the proposed additions
(`SzLogging_registerCallbackEx`, release hooks, getters, status returns) will be added when a
Senzing release ships them. `examples/generate_bindings.rs` now also writes `src/logging.rs`.
`src/bindings.rs` is unchanged (regenerating it against the 4.5.0 headers would add
`Sz_setBundleArchive*`; that is a separate change).

CI-only fix: the weekly scheduled Security Audit `vet` job had failed since 2026-08-10 because
it ran `cargo generate-lockfile` on every run, resolving the newest upstream patch releases
(e.g. libc 0.2.190, syn 3.0.6), which were not in `supply-chain/config.toml`. `Cargo.lock` is now
committed (pinned to the vetted versions) and the job runs `cargo vet --locked`. Added
`.github/dependabot.yml` (cargo + github-actions, daily, 21-day cooldown) matching sz-rust-sdk.
No source changes.

Supply chain: `cargo vet` now imports the Mozilla, Google, ISRG, Bytecode Alliance, Zcash, Embark,
Actix, Ariel OS and Fermyon audit sets and has 26 `cargo vet trust` entries for reputable
publishers (dtolnay, BurntSushi, kennykerr, rust-lang-owner, rust-lang/libc, KodrAus, emilio,
nagisa, Noratrieb), each noting its evidence. Exemptions regenerated and pruned: 29 fully audited /
2 exempted (was 0 / 31); each remaining exemption has a `notes` justification.

## [0.1.2] - 2026-07-30

CI-only fix: `cargo vet` always runs `cargo metadata --locked` internally regardless of whether
`--locked` is passed to `cargo vet` itself, so the security-audit workflow failed outright with no
committed `Cargo.lock` (this is a library crate, no lockfile committed per convention). Added a
`cargo generate-lockfile` step before it. No source changes.

## [0.1.1] - 2026-07-30

Split the `ffi` (bindings + helpers) and `codegen` features apart (`ffi` is now its own
default-on feature, separate from `codegen`). Fixes a Windows-only link failure: a
`codegen`-only consumer (a build.rs / build-dependency) that also compiled the unconditional
`bindings`/`helpers` modules would fail to link with `unresolved external symbol
SzHelper_free`, because MSVC does not reliably dead-strip an unreferenced-at-runtime extern
from a dependency crate the way macOS/Linux linkers do. Build-dependency consumers should now
use `default-features = false, features = ["codegen"]` — see README.

## [0.1.0] - 2026-07-30

Initial release. Extracted from:
- The FFI/marshaling layer (`bindings`, `helpers`) vendored into `senzing-sys`
  (Senzing's in-tree Rust binding layer, in the `G2` product repo) from
  `sz-rust-sdk` during the 4.4 binding-layer work, which had since drifted from
  its origin (different visibility, different bindgen flags).
- The error-taxonomy codegen (`codegen::generate_error_taxonomy`) that
  `senzing-sys` already generated cleanly from `szerrors.json`, now shared so
  `sz-rust-sdk` can drive its own richer `SzError` enum from the same
  classification decision instead of independently re-implementing it.

Both `senzing-sys` and `sz-rust-sdk` depend on this crate via a git dependency
pinned to a full commit SHA.
