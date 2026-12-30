# cdqn

Research repository and tooling for **cdqn** (`Qn` carrier and `Qm` formal mathematics/code unification).

> **Status:** Public specification baseline (`00`–`20`, with `08` local-only) in [`spec/`](./spec/), pure-`Init` Lean 4 sanity checks in [`proofs/`](./proofs/), reference fixtures (`01`–`08` + `lib` + `pkg.qnl.lock`) in [`examples/`](./examples/), and dependency-free Stage-0 Rust prototype in [`src/`](./src/) (`73/73` tests passing).

## Repository Layout

- [`spec/`](./spec/) — Baseline specifications and versioning rules (start at [`spec/00_index.v2.md`](./spec/00_index.v2.md))
- [`docs/BOC_CONTEXT.md`](./docs/BOC_CONTEXT.md) — `BOC` decision policy, verified `Qn` roots, and project context complement
- [`src/`](./src/) — Dependency-free Stage-0 Rust prototype (`qnlangc-stage0`: `Qexpr` checker, single monitored `QNL\0QIR` pipeline (`0x01–0x33` non-HAL opcodes incl. multi-fn `OP_CALL`, `Mod[p,k]`, `Bytes<N>`/confined host I/O, `unit_i`/`tensor_mk`/`tensor_contract`/`apply_lemma`), `Spec 15` cross-module `import` + strict `QNL:PKG:1` lockfile binding + `pcr_prev`, `SHA3-256` `--write-receipt` & `expose --receipt/--wtc` verification, unified Module Manifest + offline `guide`/`op-sig`, WAL, `Up_dep` cache, witness kernel, `QNL\0WTC` verifier)
- [`examples/`](./examples/) — Reference `*.qnl` (`Qexpr`) fixtures
- [`proofs/`](./proofs/) — Standalone pure-`Init` Lean 4 core invariant checks
- [`profiles/`](./profiles/) — Environment and calibration profiles *(local-only, gitignored)*
- [`receipts/`](./receipts/) — Empirical benchmark and verification receipts *(local-only, gitignored)*
- [`logs/`](./logs/) — Task history ([`logs/index.md`](./logs/index.md)) and workflow rules ([`logs/PREAMBLE.md`](./logs/PREAMBLE.md))

## Decision Policy (`BOC`)

Changes follow the **Best of Choices (`BOC`)** rule: maximize **`Qn` universe consistency**, then **explicitness**, then **dependency priority**. See [`docs/BOC_CONTEXT.md`](./docs/BOC_CONTEXT.md).

## Quick Check (`src/`)

```sh
cd src
cargo test
cargo run --release -- check ../examples/01_div_qr_exact_int.qnl
cargo run --release -- run ../examples/08_import_module.qnl 3 10
cargo run --release -- expose ../examples/08_import_module.qnl audit [--receipt <path>] [--wtc <path>]
```

## License

This repository uses a custom **source-available, scale-triggered license** (not plain MIT / not OSI-approved open source).

- Mandatory attribution and persistent open-core lineage apply to all copies and derivative works.
- Free for education, research, and small commercial entities below the scale threshold in [`LICENSE.md`](./LICENSE.md).
- Entities above the threshold must enter a commercial partnership / royalty agreement with the repository owner.
- Includes a defensive patent-retaliation clause.

See [`LICENSE.md`](./LICENSE.md) for full terms.
