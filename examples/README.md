# Qn Reference `*.qnl` Fixtures (Strict `02-v4` / `15-v1` Syntax)

Pure `Qexpr` (`QNL:SRC:1`) reference programs conforming strictly to the bijective 1:1 sigil rules of `spec/02_artifacts_and_qexpr.v4.md` and `export fn` rules of `spec/15_modules_imports_and_packages.v1.md`:

- [`01_div_qr_exact_int.qnl`](./01_div_qr_exact_int.qnl) — Explicit `template`/`use=`, `div_qr` remainder check, `lit(...)`, and `why="..."`.
- [`02_exact_real_refine_e.qnl`](./02_exact_real_refine_e.qnl) — `ExactReal` (`e` vs `2718/1000`), exhaustive `Bool3` `match`, fuel-billed `refine`.
- [`03_tensor_share_loop.qnl`](./03_tensor_share_loop.qnl) — Bounded `Tensor`, 1-vertex static `loop` with loop-carried fuel `%f_s`, explicit `Qbypass` `rewrite`, and single-source `share`.

*Checks:* Zero overloaded sigils (`%`, `$`, `@`, `<>`, `[]`, `{}`, `()`, `:`, `=`, `->`, `=>`, `#`), zero `ev=`/`ev:` keys in `QNL:SRC:1` files.
