# Qn Reference `*.qnl` Fixtures (Design Mode)

Pure `Qexpr` (`QNL:SRC:1`) reference programs validating `Spec 02 v3`–`14 v2` before any `src/` implementation:

- [`01_div_qr_exact_int.qnl`](./01_div_qr_exact_int.qnl) — Explicit `template/use:`, `div_qr` remainder `r == 0` integer test, `Bool` `match`, and `why:` rationale.
- [`02_exact_real_refine_e.qnl`](./02_exact_real_refine_e.qnl) — `ExactReal` comparison of `e` vs. rational, exhaustive `Bool3` `match`, and fuel-billed `refine` without rounding.
- [`03_tensor_share_loop.qnl`](./03_tensor_share_loop.qnl) — Bounded `Tensor`, 1-vertex static `loop`, explicit `Qbypass` `rewrite` marker, and single-source `share` (`Δ_A`).

*Convention:* `#` starts non-normative line comments (excluded from `qir` hashes alongside `why:`). No `ev:` keys are permitted in `QNL:SRC:1` inputs.
