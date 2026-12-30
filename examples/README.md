# Qn Reference `*.qnl` Fixtures (Strict `02-v4` / `15-v1` Syntax)

Pure `Qexpr` (`QNL:SRC:1`) reference programs conforming strictly to the bijective 1:1 sigil rules of `spec/02_artifacts_and_qexpr.v4.md` and `export fn` rules of `spec/15_modules_imports_and_packages.v1.md`:

- [`01_div_qr_exact_int.qnl`](./01_div_qr_exact_int.qnl) — Explicit `template`/`use=`, `div_qr` remainder check, `lit(...)`, and `why="..."`.
- [`02_exact_real_refine_e.qnl`](./02_exact_real_refine_e.qnl) — `ExactReal` (`e` vs `2718/1000`), exhaustive `Bool3` `match`, fuel-billed `refine`.
- [`03_tensor_share_loop.qnl`](./03_tensor_share_loop.qnl) — Bounded `Tensor`, 1-vertex static `loop` with loop-carried fuel `%f_s`, explicit `Qbypass` `rewrite`, and single-source `share`.
- [`04_mod_pk_hensel.qnl`](./04_mod_pk_hensel.qnl) — `Spec 19` `Mod[p,k]` simple-root Hensel lift (`x² - 2` mod `7 → 49`) and balanced signed lift (`bal` mod `11²`).
- [`05_crt_wrap_sat_audit.qnl`](./05_crt_wrap_sat_audit.qnl) — Counter-validation fixture combining `add_wrap`/`add_sat` at `i64::MAX`, `mod_inv`, fuel-billed `mod_pow`, cross-prime `crt_pair`, `Int` `loop`, and `cmp_lt`.
- [`06_bytes_host_io.qnl`](./06_bytes_host_io.qnl) — `Spec 16 v2` / `17 v2` bounded `Bytes<N>`, `bytes_slice`, workspace-confined `io_read`, `io_print`, and linear `IoTok` threading (banned on `tier: mcu`).
- [`07_multi_fn_call.qnl`](./07_multi_fn_call.qnl) — Multi-function `OP_CALL` (`0x0E`) calling pure helper `$square_plus_one` twice with explicit linear `Fuel` threading and `A8` capability validation.
- [`08_import_module.qnl`](./08_import_module.qnl) — `Spec 15` hash-pinned `import` (`examples/lib/math_helpers.qnl` + `examples/pkg.qnl.lock`), `$helpers.affine_step` export visibility, and `up_dep_bytes` chaining.

*Checks:* Zero overloaded sigils (`%`, `$`, `@`, `<>`, `[]`, `{}`, `()`, `:`, `=`, `->`, `=>`, `#`), zero `ev=`/`ev:` keys in `QNL:SRC:1` files.
