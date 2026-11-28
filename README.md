# fountain_operators

High-performance [`DataOperator`](https://docs.rs/fountain_engine/latest/fountain_engine/traits/trait.DataOperator.html) implementations for the Fountain Engine.

**Default build:** portable scalar kernels only (`SlabDataOperator` + `default_kernel()`). SIMD (AVX2 / NEON) and `SimdDataOperator` require `--features simd`.

## What's new in 2.2

- `SlabDataOperator::attach_view` — bind external `Bytes` windows without copying
- `view_bytes_for_id` / `bytes_for_id` / `materialize_as_bytes_view` for `Bytes` export
- `DataOperator::as_any_mut` on `SlabDataOperator` (downcast escape hatch for attach)
- Requires `fountain_engine` **2.2.0**

## Status

| Phase | Component | Status |
|-------|-----------|--------|
| 1 | `gf_kernels` (portable), `replay`, `operator_testing` | **Done** |
| 2 | `SlabStorage`, `SlabDataOperator` | **Done** |
| 2b | Scheme roundtrip + delayed replay tests | **Done** |
| 3a | `SimdDataOperator`, AVX2 `gf_kernels` (`simd` feature) | **Done** |
| 3b | NEON `gf_kernels` on aarch64/arm (`simd` feature) | **Done** |
| 4 | Traces, Criterion benches, JSONL report | **Done** |
| 5 | Agent skill, doc polish | **Done** |

See the [GitHub repository](https://github.com/shhyang/fountain_operators) for development notes and local benches.

## Dependency

Requires **`fountain_engine` 2.2.0** (GitHub tag until crates.io has it):

```toml
[dependencies]
fountain_engine = { git = "https://github.com/shhyang/fountain_engine.git", tag = "v2.2.0" }
fountain_operators = { git = "https://github.com/shhyang/fountain_operators.git", tag = "v2.2.0" }
# optional:
# fountain_operators = { git = "https://github.com/shhyang/fountain_operators.git", tag = "v2.2.0", features = ["simd"] }
```

## Usage

```rust
use bytes::Bytes;
use fountain_engine::traits::DataOperator;
use fountain_operators::{replay_operations, default_kernel, GfBlockKernel, SlabDataOperator};

// Replay a delayed encoder operation log
replay_operations(&mut my_operator, &ops);

// Portable GF(256) kernels (used by slab/SIMD operators)
let kernel = default_kernel();
let gf = fountain_engine::algebra::finite_field::GF256::new_with_primitive_polynomial(0x11D);
let mut dst = vec![1u8, 2, 3];
kernel.xor_inplace(&mut dst, &[4, 5, 6]);

// Zero-copy attach of an external payload window
let mut op = SlabDataOperator::new(4);
let owner = Bytes::from_static(&[9, 10, 11, 12, 13, 14]);
op.attach_view(7, owner, 1, 4);
```

## Testing

```bash
cargo test
cargo test --features simd
```

Differential tests compare `SlabDataOperator` / `SimdDataOperator` against `VecDataOperater` on the same random operation stream (GF2 and GF256).

## Benchmarks (phase 4)

```bash
# Regenerate committed traces (optional: --features raptor_q)
cargo run --example capture_traces --release

# Criterion (Layer 1–2)
cargo bench --features bench

# JSONL report (Layer 2: replay_wall_ms + e2e_wall_ms)
cargo run --example operators_benchmark --release
```

Traces live in `bench_data/traces/`. Layer 1 replays **encoder** ops (precoding + encoding) from the delayed `Encoder::new` log.

## Features

- *(default)* — portable `gf_kernels`, `SlabDataOperator`, tooling helpers; **no SIMD**
- `simd` — `select_kernel()`: **AVX2** on x86_64 (Haswell+), **NEON** on aarch64/arm; enables `SimdDataOperator`
- `bench` — Criterion targets `operator_replay`, `e2e_encode_decode`, `kernel_micro`
- `compare-refs` — optional throughput vs `ref/raptorq` in `kernel_micro` (requires `ref/raptorq` checkout)
- `raptor_q` — `capture_traces` example also writes a RaptorQ trace

### SIMD platform support (`--features simd`)

| Target | Runtime feature | Kernel |
|--------|-----------------|--------|
| `x86_64` / `x86` | AVX2 | 32-byte AVX2 XOR / nibble-mul |
| `aarch64` / `arm` | NEON | 16-byte NEON XOR / `vqtbl1q` mul |
| Other / feature off | — | Portable scalar |

LUTs are built from session [`GF256`](fountain_engine) (`mul_lookup`), not raptorq `Octet` tables.
`default_kernel()` is always portable; `SimdDataOperator` uses `select_kernel()`.

## End-to-end benchmarks for RFC codecs

`fountain_scheme` provides RFC codecs under `fountain_scheme::rfc`. Benchmark with `SlabDataOperator` / `SimdDataOperator` alongside `fountain_utility::VecDataOperater` using [`real_symbol_benchmark`](https://docs.rs/fountain_utility/latest/fountain_utility/).

| RFC codec | Scheme type | Benchmark shape |
|-----------|-------------|-----------------|
| RFC 6330 RaptorQ | `fountain_scheme::rfc::rq::RaptorQSysCode` | padded codec @ K = 5008; symbol sizes 128 and 1500 |
| RFC 5053 Raptor-10 | `fountain_scheme::rfc::r10::Raptor10SysCode` | systematic codec @ k = 5000; symbol sizes 128 and 1500 |

```toml
[dependencies]
fountain_engine = { git = "https://github.com/shhyang/fountain_engine.git", tag = "v2.2.0" }
fountain_scheme = { git = "https://github.com/shhyang/fountain_scheme.git", tag = "v2.2.1" }
fountain_utility = { git = "https://github.com/shhyang/fountain_utility.git", tag = "v2.2.0" }

[dev-dependencies]
fountain_operators = { git = "https://github.com/shhyang/fountain_operators.git", tag = "v2.2.0", features = ["simd"] }
```

## License

MIT License. See [LICENSE](LICENSE).

AI / machine-learning training on this code requires a separate license
from the copyright holder; see [NOTICE](NOTICE). That notice does not
change the MIT grant for ordinary use, modification, and redistribution.
