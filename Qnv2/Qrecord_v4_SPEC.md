# Qrecord v4 ? Direct Positional Canonical Receipt (Active)

Status: `CANDIDATE_LOCKED_FOR_L1-L6,Theta1` (Axiom 13). Supersedes v3 (`REJECTED_EXPERIMENT`, kept immutable) and v2b history for the covered receipt set. Authoritative immutable archive remains the sealed `m0..m10` JSON receipts; `*.qrec4` is the active compact canonical form for `L1-L6,Theta1` going forward.

## Scope
- Covered by this spec/lock: `m4..m10` (`L1-L6,Theta1`) direct positional receipts (`*.qrec4`).
- No global completeness claim. No compression algorithm/tool. No runtime/Wasm/C/Rust change.

## Grammar (locked)
- Encoding: UTF-8, no BOM.
- Line ending: LF (`\n`) between lines only. **No trailing LF** at EOF.
- No whitespace padding around `|`.
- Fixed line-tag order: `Q4 -> [C] -> D -> <fixed-column domain rows...> -> T -> E* -> Y -> P`.
- `P` is always the final line: `P|sha3-384|<96-lowercase-hex>` = SHA3-384 over all preceding bytes (the full payload before the final `\nP|...` line, i.e. everything before the final line).
- Forbidden in payload: `{`, `}`, `"`, `%`, no `i:/s:/b:` type prefixes, no dotted-path JSON flattening, no duplicated prose (`claim`, verbatim lemma statements, `remedy`, diagnostic rule definitions live in `Qnv2/LEMMAS_DES0_1.md` referenced by schema_id).
- Compact value escaping inside data strings only: `~` -> `~~`, `|` -> `~p` (parser reverses). No other `%` escapes.
- Booleans: `1`/`0` in positional fields; `T`/`F` inside compact values. Integers are decimal. `null` literal where needed.

## Validation (fail-closed = REJECTION_BY_GATEWAY)
Reject on: unknown tag, wrong column count, out-of-order row, trailing LF, CR, padded whitespace around `|`, forbidden char, bad/missing `P` digest, unknown schema.

## Common rows
- `Q4|<schema_id>|<alg_tag>|<profile>|<calibration>|<target>|<all_pass:0|1>`
- `D|<epoch_logical>|<trace_eq:0|1>|<wall_in_hpub:0|1>|<metrics>,<error>,<opt_in_trace>,<causal_event>`
- `Y|<hashes_eq:0|1>|sha3-384:<96hex>|sha-256:<64hex>` (replay hashes of TRACE_OFF==TRACE_ON canonical run)
- `P|sha3-384|<96hex>`

## Per-schema fixed-column domain rows

### l1-v1 (`m4-l1-rep-closure.qrec4`, target `L1`)
- `X|<s:U|S>|<w>|<lo>|<hi>|<ok>|<ovf>|<fail>` (6 rows: U/S ? w in {1,2,4})
- `B|<s:U|S>|<w>|<lo>|<hi>|<probes>|<comma_base_values>` (8 rows: U/S ? w in {8,16,32,64})
- `T|<exh_cases>|<exh_ok>|<exh_ovf>|<bnd_cases>|<inv_cases>|<fail>|<COV|NO>`
- `E|<code>|<op>|<pc>|<lo..hi>|<obs>` (3 rows)

### l2-v1 (`m5-l2-div-euc.qrec4`, target `L2`)
- `X|<s>|<w>|<lo>|<hi>|<domain_size>|<pairs>|<cases>|<ok>|<div0_rejects>|<overflow_rejects>|<witness_rejects>|<failures>` (6 rows)
- `B|<s>|<w>|<lo>|<hi>|<comma_base_values>` (8 rows)
- `G|exhaustive_totals|<cases>|<ok>|<adv_witnesses>|<adv_rejected>|<adv_failures>|<r_z_preserved_ok>|<rejects_or_errors>|<failures>|<cov>`
- `G|boundary_totals|<cases>|<ok>|<adv_witnesses>|<adv_rejected>|<r_z_preserved_ok>|<failures>|<cov>`
- `G|intmin_overflow|<cases>|<failures>|<cov>`
- `G|budget_guard|<cases>|<failures>|<cov>`
- `G|trunc_negative|<cases>|<failures>|<cov>`
- `T|<exh_cases>|<bnd_cases>|<intmin_cases>|<budget_guard_cases>|<trunc_cases>|<adv_witnesses>|<adv_rejected>|<r_z_preserved_ok>|<failures>|<cov>`
- `E|<code>|<op>|<pc>|<expected_compact>|<observed_compact>[;q_star=<n>][;r_star=<n>]`

### l3-v1 (`m6-l3-move-hold.qrec4`, target `L3`)
- `R|tier|<id>|<name>|<latency>`
- `R|cost_row|<i>|<csv costs>`
- `R|mode|<id>|<name>`
- `G|matrix|<cases>|<hold_ok>|<hold_cross_tier_rejected>|<cross_tier_read_write_ok>|<same_tier_read_write_rejected>|<sync_to_nvm_ok>|<invalid_sync_rejected>|<failures>|<cov>`
- `G|invalid|<cases>|-|-|-|-|-|-|<failures>|<cov>`
- `G|chains|<cases>|<chains>|<ok_chains>|-|-|-|-|<failures>|<cov>`
- `G|asymmetry_budget|<cases>|-|-|-|-|-|-|<failures>|<cov>`
- `T|<matrix_cases>|<invalid_cases>|<chain_cases>|<chain_count>|<asymmetry_budget_cases>|<total_cases>|<failures>|<cov>`
- `E|<code>|<op>|<pc>|<payload_compact>|` (payload = error object minus remedy)

### l4-v1 (`m7-l4-work-span.qrec4`, target `L4`)
- `O|<opcode>|<name>|<kind>|<delta_u>|<delta_tau>|<delta_s>` (23 rows)
- `G|single_op|<checks>|<runtime>|<static_hold_terminal>|<failures>|<cov>`
- `G|join|<triples>|<pairs>|<failures>|<cov>`
- `G|dag_loops|<traces>|<diamond_cases>|<failures>|<cov>`
- `G|budget_boundary|<cases>|<failures>|<cov>`
- `T|<single_op_checks>|<single_op_runtime>|<single_op_static_hold_terminal>|<join_triples>|<exhaustive_join_pairs>|<dag_loop_traces>|<budget_boundary_cases>|<total_checks>|<failures>|<cov>`
- `E|<code>|<op>|<pc>|<payload_compact>|`

### l5-v1 (`m8-l5-qcc-taint.qrec4`, target `L5`)
- `C|proof|<lemma_id>|<family>|<dcc_req_kv>|<u_check>|<tau_check>|<steps_check>|<space_bytes>|<t_phys_proj>|none`
- `G|lattice|<ops>|<checks>|<leaks>|<failures>|<cov>`
- `G|gateway|<cases>|<rejects>|<reject_codes_csv>|<failures>|<cov>`
- `G|branchless|<cases>|<non_interference_pairs>|<non_interference_mismatches>|<value_failures>|<failures>|<cov>|<ops_per_case>|<steps_per_case>|<tau_per_case>|<u_per_case>|<mem_offsets>|<domain>|<taint_out_set_csv>`
- `T|<lattice_checks>|<gateway_cases>|<gateway_rejects>|<exhaustive_branchless_cases>|<exhaustive_branchless_non_interference_pairs>|<total_checks>|<failures>|<cov>`
- `E|<code>|<op>|<pc>|<payload_compact>|`

### l6-v1 (`m9-l6-frame-bounds.qrec4`, target `L6`)
- `C|check|<target>|<family>|<dcc_req_kv>|<u_budget>|<tau_span>|<steps>|<space_bytes>|<t_phys_proj>|<outcome>`
- `R|cost_model|alloc_base=<n>,drop=<n>,load=<n>,store=<n>,tier_lat.DRAM=<n>,tier_lat.L1=<n>`
- `G|exhaustive_bounds|<cases>|<valid_cases>|<invalid_cases>|<wraparound_cases>|<oob_op_rejects>|<zero_uninit_checks>|<failures>|<memory_unchanged_on_reject>|<cov>`
- `G|alloc_guards|<cases>|<rejects>|<boundary_ok>|<failures>|<cov>`
- `G|ownership_taint_guards|<cases>|<rejects>|<reject_codes_csv>|<failures>|<cov>`
- `G|budget_guards|<cases>|<rejects>|<boundary_ok>|<reject_codes_csv>|<failures>|<memory_unchanged_on_reject>|<cov>`
- `T|<cases>|<failures>|<cov>`
- `E|<code>|<op>|<pc>|<payload_compact>|`

### theta1-v1 (`m10-theta1-composition.qrec4`, target `Theta1`)
- `C|composition|Theta1|theta1_composition|<meet_dcc_req_kv>|0|0|0|0|none|COVERED_DOMAIN`
- `R|dep|<Lx>|<file>|<bytes>|<sha3_384>|<sha256>|<receipt_verified>`
- `R|depends_on|<csv>`
- `R|lemma_dep|<i>|<sanitized verbatim>`
- `R|cost|<name>|<compact_value>`
- `G|atomic_boundary|<cases>|<failures>|<cov>|<runtime_descriptors>`
- `G|meet|<card_pairs>|<pairwise_conflicts>|<merge_conflicts>|<finite_binding_cases>|<finite_binding_rejected>|<finite_binding_admissible>|<finite_binding_cov>|<finite_binding_failures>|<all_embedded_deps_satisfied>|<unsatisfied_deps>|<profile_binding_satisfies_meet>|<t_phys_proj_excluded_from_h_pub>|<mode_values_present_count>`
- `R|meet_status|<status>|<t_phys_proj>|<tentative_boc_card_status>`
- `R|card_source|<Lx>|<source>`
- `R|profile_binding|<compact_value>`
- `R|embedded_card_l5|<compact_value>`
- `R|embedded_card_l6|<compact_value>`
- `R|binding_domain|<field>|<compact_value>`
- `G|serial_trace|<serial_traces>|<runs>|<exact_runs_halted>|<exact_steps_executed>|<u_deficit_runs_total>|<u_deficit_runs_typed_exhausted>|<s_deficit_runs_total>|<s_deficit_runs_typed_exhausted>|<failures>|<cov>`
- `R|serial_alphabet|<csv>`
- `R|witness|<name>|<compact_value>`
- `G|fail_closed|<cases>|<failures>|<cov>|<state_and_seal_reserve_unchanged>`
- `F|<id>|<expected>|<observed>|<failures>|<state_unchanged>|<seal_reserve_unchanged>`
- `R|discrepancy|<compact_value>` (when present)
- `R|theta1_invariant|<text>`
- `R|status|<status>|conditional=<0|1>`
- `K|<breakdown_key>|<checks>|<failures>`
- `T|<cases>|<checks>|<failures>|<cov>`
- `R|case_breakdown|<key>|<value>`

## Axiom 13 / immutability
- Never overwrite committed receipt/candidate filenames in place. New format = new versioned filenames (`*.qrec4`).
- Sealed `m0..m10` JSON receipts remain immutable authoritative archives.
- `*.qrecord` (v3, REJECTED_EXPERIMENT) bytes remain immutable for audit.

## Verification evidence (V2-T18)
- Generator: pure Python 3 stdlib, direct positional emission (no JSON flattening, no dotted-path). Temp dir deleted after generation.
- 7/7 `H=0` semantic equivalence vs sealed JSON oracles (counts/bounds/totals/card metrics/error codes/ops/pcs/expected/observed/replay hashes/all_pass).
- 7/7 zero forbidden chars (`{ } " %`), no BOM/CR/trailing LF, valid `P|sha3-384` digest.
- 7/7 deterministic replay (double-run byte-identical).
- 6/6 fail-closed validator per receipt (unknown tag, wrong col count, out-of-order, trailing LF, padded whitespace, bad digest) = 42/42 rejections.
- Size/tokens (all smaller): m4 3456->1118 (-67.65%), m5 5990->1596 (-73.36%), m6 4335->1630 (-62.40%), m7 5373->1354 (-74.80%), m8 4370->1316 (-69.89%), m9 5545->1936 (-65.09%), m10 13158->6926 (-47.36%); TOTAL 42227->15876 (-62.40% bytes, -63.02% lex tokens).
