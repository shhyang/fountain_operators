# Changelog

All notable changes to the [`fountain_operators`](https://github.com/shhyang/fountain_operators) library are documented here.

## [2.3.0] - 2026-11-29

### Added

- **`VecDataOperater`** golden in-memory operator (moved from `fountain_utility`).

### Changed

- Depends on `fountain_engine` **2.3.0**.
- `SlabDataOperator` remains the Conet-style storage backend.

## [2.2.1] - 2026-11-28

### Changed

- Depends on `fountain_engine` **2.2.1** via crates.io (no git dependency).

## [2.2.0] - 2026-11-28

### Added

- `SlabDataOperator::attach_view` / `SlabStorage` external `Bytes` windows.
- `DataOperator::as_any_mut` override on `SlabDataOperator`.
- `view_bytes_for_id` / `bytes_for_id` / `materialize_as_bytes_view` so callers can
  export attached views zero-copy and promote exclusive slots to `Bytes` views.
- `bytes` dependency for attached-view owners.

### Changed

- Depends on `fountain_engine` **2.2.0**.
- View-aware XOR paths materialize destinations / copy from attached sources.

## [2.0.0] - 2026-10-31

### Added

- **`Operation` N/range support** in `SlabDataOperator` / `SimdDataOperator`:
  `EnsureZeroRange`, `MoveToN`, `CopyToN` (and matching `DataOperator` helpers).
- Live-set tracking and JSON trace mapping for the new ops (`operator_testing`,
  `trace_format`).
- **`NOTICE`**: AI / ML training requires a separate written license (soft notice;
  does not modify the MIT grant). Packaged via `include`.

### Changed

- **`fountain_engine` dependency** bumped to **2.1.0**.
- README: crates.io-oriented dependency snippet; license + NOTICE blurb.

### Notes

- Intended for crates.io after `fountain_engine` 2.1.0 is published.
- Monorepo-only GF(256) shuffle-LUT kernel work remains out of this release.

## [1.1.0] - 2026-07-17

### Changed

- **`fountain_engine` dependency** bumped to **2.0.0** (SystemSolver-based engine).
- **Dev-dependencies** `fountain_utility` / `fountain_scheme` bumped to **2.0.0**.

### Added

- **`Operation::EnsureZeroOne` support** in `SlabDataOperator`, operator testing live-set tracking, JSON trace mapping (serialized as `EnsureZero` with a single id), and trace replay id collection.

### Notes

- Distributed via [GitHub](https://github.com/shhyang/fountain_operators) only (not crates.io). This major tracks the engine / utility / scheme 2.x cutover.
- Monorepo-only GF(256) shuffle-LUT kernel work is not part of this release.

## [1.0.0] - 2026-06-10

### Added

Initial release for [`fountain_engine`](https://github.com/shhyang/fountain_engine) **1.3+** (distributed via [GitHub](https://github.com/shhyang/fountain_operators), not crates.io).

- **`gf_kernels`** — portable GF(256) block XOR / multiply; optional **AVX2** (x86_64) and **NEON** (aarch64) via `simd` feature (`select_kernel()`, `default_kernel()`).
- **`SlabDataOperator`** / **`SlabStorage`** — slab-allocated in-memory `DataOperator` matching `VecDataOperater` semantics.
- **`SimdDataOperator`** — slab operator with runtime kernel dispatch (`simd` feature).
- **`tooling` feature** (default):
  - `replay` — replay delayed-encoder operation logs.
  - `operator_testing` — differential testing against a reference operator.
  - `scheme_operator_testing` — on-the-fly and delayed scheme roundtrip helpers.
  - `trace_format` — JSON trace capture for benchmarks.
  - `bench_report` — median / throughput helpers for JSONL reports.

### Dependencies

- Requires `fountain_engine` **1.3.1** (published legacy solver API).

### Packaging

- Library `src/` and integration **tests** ship from the GitHub repo (`autobenches` / `autoexamples` disabled so repo-local Criterion targets are not part of the default library build).
- Criterion **benches**, **examples** (`capture_traces`, `operators_benchmark`), and `bench_data/` remain in the [GitHub repo](https://github.com/shhyang/fountain_operators) for local development (use monorepo or standalone repo with `bench` feature when added).

### Notes

- Used as an optional **dev-dependency** by `fountain_raptor_q` / `fountain_raptor_10` performance examples (`SlabDataOperator`, `SimdDataOperator`).
