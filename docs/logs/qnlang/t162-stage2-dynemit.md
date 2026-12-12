---
layout: page
title: QnLang T162 Stage-2 dynamic general emitter (dynemit.qnl insn builder + multi-byte CBOR framer)
description: Additive dynemit.qnl replaces hardcoded 37/54-chunk templates with a dynamic insn-word builder and word-packed multi-byte CBOR framer; byte-exact 283/428 B envelopes in Rust==Python; measured B_hat 13308/13668
nav_exclude: true
---

# T162 — Stage-2 Dynamic General Emitter (`dynemit.qnl`)

- Date: 2026-12-12.
- Baseline: `9543aeb272c9a0404024138a1da8fb65ab331482` (`main == origin/main`, clean; T159 sealed) + T160 fix `6ada7b2` (HEAD at task start `6ada7b25…`).
- Scope (F19 QnLang-only, strictly additive): new `src/qnlangc-stage1/dynemit.qnl` (1759 lines, LF sha256 `5da8bb5d…`), new `src/qnlangc/tests/stage2_dynemit.rs` (3 tests), this receipt, `docs/logs/qnlang/index.md`, `docs/logs/CONTEXT_BOOT.md`. All six pre-existing `.qnl` seed files and all prior test files byte-identical (pins untouched; CRLF checkout form restored after runs).
- Pre-read (incl. §2 lineage lookup): `cbor.qnl` (single-byte heads only), `pipeline.qnl` (T158 stages), `t158`/`t160` receipts, T161 preflight (envelope layout probed: Map keys 0–9, key-6 framed stream, key-5=1, key-9 empty for reference exprs).

## Design

- **`build_words(nodes) -> Q(array)<u64, cap(48)>`** — dynamic insn builder: reads `nodes[1]`/`nodes[2]`, extracts lv/sign/tg, discriminates literal-vs-ADD by `tg(nodes[1])==0` (T158 finding), rank-swaps ADD operands (T155 digest order via `!=` decomposition), then appends the framed stream `[0,0,N]` + anchor `CONST 0` + value `CONST`(s) (imm `[sign,cnt,mag?]`, `cnt` always present) + `ADD` + `EMIT [15,1,0,0]` + `HALT [16,0]` into a variable-length word array, padded to len 44 with the true count stored in slot 43. No 37/54 template slot functions.
- **`frame_envelope(words) -> Q(array)<u64, cap(64)>`** — word-packed multi-byte CBOR framer (dynemit-local helpers; `cbor.qnl` untouched): constant overhead words (map head + keys 0–4 prefix, packed at generation time) + runtime-composed word 9 (head bytes with info-24/25 selection on the key-6 byte length, shortest-form) + payload words stitched across the unaligned head boundary (`(w<<24)|(w'>>40)` / `(w<<16)|(w'>>48)` by variant) + suffix words (keys 7/8/9 = `Array(0)`), empty key-9 callee list. Output is the envelope as big-endian u64 words (36 lit / 54 add); the harness packs/truncates to 283/428 B (stage1_emit transport idiom).
- **Tests** feed synthetic parser-format binds (`nodes[1]`, `nodes[2]` measured from Stage-1 driver traces) directly to `build_words`: the lex/parse stages are already covered end-to-end by `stage2_pipeline_seed` (T158), and dynemit's input contract is exactly the bind array. This keeps executed-step counts — and with them QnIR's quadratic per-step store-hash cost — inside the calibrated caps (see below). Assertions: gates-clean, `qir-enc-5` lowering (`B_hat` measured 13308 lit / 13668 add, assert ≤20000), Rust==Python key+trace parity, byte-for-byte equality with `reference_cbor` (283/428 B), re-execution scalars 0/7 in both artifacts.

## Measured findings (drove the final shape)

1. **Fold is container-length-bounded**: `Q(fold) words over [1..<44]` on a len-25 array executed only 24 iterations. Packing therefore iterates `[0..<44]` over builder-padded len-44 words (count in slot 43).
2. **Guarded-index arr_get does not survive lowering scheduling**: a masked-clamp `arr_get(words, sidx)` in a fold body executes as `arr_get(words, i)` immediately after the iteration constant, before the clamp computation — fatal at `i==len`. Padding removes the need for guards entirely.
3. **Per-step P1 hash serializes the whole immutable store** (`interp.rs` `config_p2`: sorted store keys + CBOR of every value/container version, every insn). A cap(512) byte-array framer (~430 container versions) made release-QnIR eval ~320 s and Python >300 s for one case despite byte-exact output; the word-packed cap(64) output (≤54 versions of ≤54 words) drops this to ~12 s Rust per case. Initial byte-array version was probe-verified byte-exact (283/428 B) before the redesign.
4. `Q(0)` literal binds require a genesis `Q(anchor)` in the module (declared `dz`, as in `parser.qnl`); fold `init(bind)` borrows the container (explicit `Q(drop)` after the fold).

## Verification (all events)

| Event | Command | Result | Exit | Elapsed |
|---|---|---|---:|---:|
| FAILURE (probe ×6, each diagnosed) | Python/cliprobe lowers of generated `dynemit.qnl` | `wl` namespace collision in fold body; missing genesis anchor; affine missing-drop on fold-init bind; literal `nswap`/`vf` generator interpolations; zero-imm missing cnt word; inverted `isbig`; fold-bound + arr_get-hoist fatals at runtime | 1 | each <1 s lower |
| SUCCESS (probe) | byte-array framer end-to-end (lit0+add34) | byte-exact 283/428 B but Rust eval 518 s/624 s, QnIR `B_hat` 66970/69870 — rejected on caps, redesigned word-packed | 0 | ~19 min total probe time |
| SUCCESS (probe) | word-packed framer end-to-end (lit0+add34) | byte-exact; `B_hat` 13308/13668 (DP==executed); Rust eval 11.8 s/13.0 s | 0 | ~30 s |
| SUCCESS | targeted `--test stage2_dynemit` (600 s cap) | **3/3** (library purity/pins + 2 byte-exact cases) | 0 | 62.42 s |
| SUCCESS | full `CARGO_INCREMENTAL=0 cargo test --offline -q` (1500 s cap) | **167/167** under cap | 0 | 1285.11 s |
| SUCCESS | CRLF checkout restored (diff quiet); `git diff --check` EXIT=0; scope = exactly the 5 T162 paths | EXIT=0 | 0 | not timed |

## Frozen artifacts

`types be1e5d89…` (CRLF), `cbor 67e02e42…`, `lexer 9dc8d381…`, `parser d32da327…`, `emit af1df81a…`, `pipeline f334a21c…` — all untouched; `dynemit.qnl` LF `5da8bb5d…`. `src/qnlangc` **167/167**. QnIR `[PENDING]`, QnLang `[PENDING]`. Sealed by the T162 commit recorded in `git log` (no self-hash amend).
