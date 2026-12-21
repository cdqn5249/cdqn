# Qrecord v4 ? Direct Positional Canonical Receipt (Active)

Status: `CANDIDATE_LOCKED_FOR_L1-L6,Theta1,Theta3,Theta2,K1,RECON,QIR2EXT,BOCBENCH,PE32PLUS,BOCCARD` (Axiom 13). Supersedes v3 (`REJECTED_EXPERIMENT`, kept immutable) and v2b history for the covered receipt set. Authoritative immutable archive remains the sealed `m0..m10` JSON receipts; `*.qrec4` is the active compact canonical form for covered receipts (`m4..m17`).

## Scope
- Covered by this spec/lock: `m4..m10` (`L1-L6,Theta1`), `m11` (`Theta3`, SIMEMP sufficiency only), `m12` (`Theta2`, COVERED_DOMAIN), `m13` (`K1`, COVERED_DOMAIN), `m14` (`RECON`, des0.1 reconciliation), `m15` (`QIR2EXT`, reconciled ops 13..=22 simulation), `m16` (`BOCBENCH`, unified BOC_Card audit + exact footprint benchmark), `m17` (`PE32PLUS`, PE32+ x86-64 native L1 target), and `m18` (`BOCCARD`, `BOC_Card` v1 canonical locked contract + compatibility meet) direct positional receipts (`*.qrec4`).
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



### theta3-v1 (`m11-theta3-sim.qrec4`, target `Theta3`, SIMEMP sufficiency only)
- `C|simemp|Theta3|simemp_sufficiency|<dcc_req_kv>|<seal_reserve>|<w_gate>|<R_profile>|COVERED_DOMAIN`
- `R|dep|<lid>|<file>|<bytes>|<sha3_384>|<present>|<digest_ok>|<schema_ok>` (one per m4..m10 dependency)
- `G|dep_check|<total>|<ok>|<fail>|<all_ok>`
- `R|m10_sha3_384|<sha3_384>`
- `R|m3_crosscheck|<file>|<bytes>|<sha3_384>|<cases>|<pass>|<fail>|<all_pass>|<historical_read_only>`
- `V|POS|<id>|<qir2_bytes>|<qir2_sha3>|<elf_bytes>|<elf_sha3>|<l2_status>|<l2_exit>|<native_exit>|<h0>|<u>|<tau>|<s_crit>|<seal_reserve>|<s_le_tau_le_u>|<ok>`
- `G|positive|<total>|<pass>|<fail>|<all_ok>`
- `V|TRAP|<id>|<qir2_bytes>|<qir2_sha3>|<elf_bytes>|<elf_sha3>|<l2_status>|<l2_error>|<native_exit>|<l2_trap>|<native_trap>|<seal_reserve>|<seal_unchanged>|<state_unchanged>|<ok>`
- `G|runtime_trap|<total>|<pass>|<fail>|<all_ok>`
- `V|BUDGET|<id>|<qir2_bytes>|<qir2_sha3>|<l2_status>|<l2_error>|<u>|<tau>|<s_crit>|<seal_reserve>|<no_binary_emitted>|<state_unchanged>|<seal_unchanged>|<ok>`
- `G|budget|<total>|<pass>|<fail>|<all_ok>`
- `X|<gate_id>|<rejected>|<observed>|<no_binary_emitted>|<ok>`
- `G|validator_gate|<total>|<pass>|<fail>|<all_ok>`
- `R|ops_covered|<csv 0..12>`
- `R|determinism|<qir2_double_run_eq>|<elf_double_run_eq>|<receipt_double_run_eq>|<trace_off_eq_trace_on>`
- `R|scope|SIMEMP_sufficiency_only|COVERED_DOMAIN|no_general_proof|no_global_completeness`
- `T|<positive>|<runtime_trap>|<budget>|<validator_gate>|<total>|<pass>|<fail>|<all_ok>`

### theta2-v1 (`m12-theta2-price-tier.qrec4`, target `Theta2`, COVERED_DOMAIN)
- `C|theta2|Theta2|price_tier_crossover|<dcc_req_kv>|<seal_reserve>|<w_gate>|<R_profile>|COVERED_DOMAIN`
- `R|dep|<lid>|<file>|<bytes>|<sha3_384>|<present>|<digest_ok>|<schema_ok>` (one per m4..m11 dependency)
- `G|dep_check|<total>|<ok>|<fail>|<all_ok>`
- `R|m11_sha3_384|<sha3_384>`
- `R|m2_crosscheck|<file>|<bytes>|<sha3_384>|<checks>|<counterexamples>|<status>|<read_only>`
- `B|COLD|<name>|<u>|<tau>|<s_crit>|<mem_bus>|<decoupled_tau_u_tau_t>|<holds_uncal>|<ok>`
- `G|cold_bypass|<total>|<pass>|<fail>|<all_ok>`
- `B|CROSS|<tier>|<kd>|<kt>|<thr_w>|<thr_t>|<admit_at>|<admit_above>|<uncal_reject>|<uncal_code>|<ok>`
- `G|crossover_sweep|<total>|<pass>|<fail>|<rows_recorded>|<all_ok>`
- `X|TAINT|<alg>|<taint>|<admit>|<code>|<ok>`
- `G|taint_gate|<total>|<pass>|<fail>|<all_ok>`
- `B|BATCH|<k>|<flat_total>|<batched_total>|<saving>|<amortized_saving>|<exact_accounting>|<monotone_per_item>|<ok>`
- `G|batching|<total>|<pass>|<fail>|<all_ok>`
- `B|CODEC|<desc>|<delta_h>|<u_codec>|<delta_u_move>|<total>|<baseline>|<admitted>|<ok>`
- `G|codec|<total>|<pass>|<fail>|<all_ok>`
- `B|TIER|hold_zero|<src>|<dst>|<mode>|<d>|-|-|<ok>`
- `B|TIER|cross_tier_ge1|<src>|<dst>|<mode>|<d>|-|-|<ok>`
- `B|TIER|nvm_dominates_dram|<src>|<dst_dram>|<d_dram>|<dst_nvm>|<d_nvm>|-|<ok>`
- `B|TIER|s_le_tau_le_u|<src>|<dst>|<u>|<tau>|<s_crit>|-|<ok>`
- `G|tier_price|<total>|<pass>|<fail>|<all_ok>`
- `R|m6_residual|<note>|<cross_tier_read_write_ok>|<same_tier_read_write_rejected>|<recorded_not_mutated>`
- `R|determinism|<qir2_double_run_eq>|<elf_double_run_eq>|<receipt_double_run_eq>|<trace_off_eq_trace_on>`
- `R|scope|SIMEMP_sufficiency_only|COVERED_DOMAIN|no_general_proof|no_global_completeness`
- `T|<cold>|<crossover>|<taint>|<batch>|<codec>|<tier>|<total>|<pass>|<fail>|<all_ok>`

### k1-v1 (`m13-k1-hybrid-dag.qrec4`, target `K1`, COVERED_DOMAIN)
- `C|k1|K1|bounded_hybrid_dag|<dcc_req_kv>|<seal_reserve>|<w_gate>|<R_profile>|COVERED_DOMAIN`
- `R|dep|<lid>|<file>|<bytes>|<sha3_384>|<present>|<digest_ok>|<schema_ok>` (one per m4..m12 dependency; no redundant hash lines)
- `G|dep_check|<total>|<ok>|<fail>|<all_ok>`
- `V|<kind>|<name>|<expect>|<reason>|<match>|<u_used>|<tau>|<s_crit>|<u_rem>|<s_rem>|<w_gate_billed>|<work>|<b_principal>|<seal_unchanged>|<state_no_partial_commit>|<s_le_tau_le_u>|<no_double_charge>|<ok>`
- `G|accept|<total>|<pass>|<fail>|<all_ok>`
- `G|reject|<total>|<pass>|<fail>|<all_ok>`
- `G|invariants|<s_le_tau_le_u>|<seal_unchanged>|<state_no_partial_commit>|<no_double_charge>|<wgate_once>|<budget_nonneg>|<all_ok>`
- `R|determinism|<qir2_double_run_eq>|<case_double_run_eq>|<receipt_double_run_eq>|<trace_off_eq_trace_on>`
- `R|scope|SIMEMP_sufficiency_only|COVERED_DOMAIN|no_general_proof|no_global_completeness`
- `T|<accept>|<reject>|<total>|<pass>|<fail>|<all_ok>`

### recon-v1 (`m14-recon-des0-1.qrec4`, target `RECON`, COVERED_DOMAIN)
- `C|recon|RECON|qir2_recon_v1_1|<dcc_req_kv>|<seal_reserve>|<w_gate>|<R_profile>|COVERED_DOMAIN`
- `R|dep|<lid>|<file>|<bytes>|<sha3_384>|<present>|<digest_ok>|<schema_ok>` (one per m4..m13 dependency; no redundant hash lines)
- `G|dep_check|<total>|<ok>|<fail>|<all_ok>`
- `O|<op>|<name>|<kind>|<du>|<dtau>|<ds>` (canonical opcode table 0..=22)
- `G|opcode_bijection|<count>|<bijection>|<prefix_0_12_ok>|<join17>|<assert22>`
- `B|ALLOC_HIST|<model>|<du>|<dtau>|<ds>|<ok>`
- `B|TIER|<name>|<ok>`
- `R|m6_residual|<note>|<recorded_not_mutated>|<future_schema>|<ok>`
- `B|INV|<op>|<name>|<kind>|<du>|<dtau>|<ds>|<ok>`
- `G|invariants|<total>|<pass>|<fail>|<all_ok>`
- `X|<name>|<rejected>|<ok>`
- `G|fail_closed_rules|<total>|<pass>|<fail>|<all_ok>`
- `R|determinism|<qir2_double_run_eq>|<case_double_run_eq>|<receipt_double_run_eq>|<trace_off_eq_trace_on>`
- `R|scope|COVERED_DOMAIN|no_general_proof|no_global_completeness|axiom13_no_mutation`
- `T|<inv>|<hist>|<tier>|<fc_rules>|<total>|<pass>|<fail>|<all_ok>`

### qir2ext-v1 (`m15-qir2-ext-sim.qrec4`, target `QIR2EXT`, COVERED_DOMAIN)
- `C|qir2ext|QIR2EXT|qir2_ext_13_22|<dcc_req_kv>|<seal_reserve>|<w_gate>|<R_profile>|COVERED_DOMAIN`
- `R|dep|<lid>|<file>|<bytes>|<sha3_384>|<present>|<digest_ok>|<schema_ok>` (one per m4..m14 dependency; no redundant hash lines)
- `G|dep_check|<total>|<ok>|<fail>|<all_ok>`
- `V|POS|<id>|<qir2_bytes>|<qir2_sha3>|<elf_bytes>|<elf_sha3>|<l2_status>|<l2_exit>|<native_exit>|<h0>|<u>|<tau>|<s_crit>|<seal_reserve>|<s_le_tau_le_u>|<ok>`
- `G|positive|<total>|<pass>|<fail>|<all_ok>`
- `V|TRAP|<id>|<qir2_bytes>|<qir2_sha3>|<elf_bytes>|<elf_sha3>|<l2_status>|<l2_error>|<native_exit>|<l2_trap_or_ok>|<seal_reserve>|<seal_unchanged>|<state_unchanged>|<ok>`
- `G|runtime_trap|<total>|<pass>|<fail>|<all_ok>`
- `V|BUDGET|<id>|<qir2_bytes>|<qir2_sha3>|<l2_status>|<l2_error>|<u>|<tau>|<s_crit>|<seal_reserve>|<no_binary_emitted>|<state_unchanged>|<seal_unchanged>|<ok>`
- `G|budget|<total>|<pass>|<fail>|<all_ok>`
- `X|<gate_id>|<rejected>|<observed>|<no_binary_emitted>|<ok>`
- `G|validator_gate|<total>|<pass>|<fail>|<all_ok>`
- `R|ops_covered|<csv 13..22>`
- `R|determinism|<qir2_double_run_eq>|<elf_double_run_eq>|<receipt_double_run_eq>|<trace_off_eq_trace_on>`
- `R|scope|SIMEMP_sufficiency_only|COVERED_DOMAIN|no_general_proof|no_global_completeness`
- `T|<positive>|<runtime_trap>|<budget>|<validator_gate>|<total>|<pass>|<fail>|<all_ok>`

### bocbench-v1 (`m16-boc-bench.qrec4`, target `BOCBENCH`, COVERED_DOMAIN)
- `C|bocbench|BOCBENCH|boc_card_unified_bench|<dcc_req_kv>|<seal_reserve>|<w_gate>|<R_profile>|COVERED_DOMAIN`
- `R|dep|<lid>|<file>|<bytes>|<sha3_384>|<present>|<digest_ok>|<schema_ok>` (one per m4..m15 dependency; no redundant hash lines)
- `G|dep_check|<total>|<ok>|<fail>|<all_ok>`
- `A|<mid>|<card_origin>|<mode>|<family>|<u_budget>|<tau_span>|<steps>|<space_bytes>|<qrec_bits>|<qrec_bytes>|<json_bytes_or_dash>|<outcome>` (honest presence; no fabricated fields)
- `G|card_audit|<total>|<pass>|<fail>|<all_ok>`
- `R|boc_card_status|TENTATIVE_UNFIXED|no_fabrication|exact_honest_presence`
- `F|<source>|<name>|<qir2_bytes>|<qir2_bits>|<elf_bytes>|<elf_bits>|<code_insts>|<u>|<tau>|<s_crit>|<frame_bytes>|<seal_reserve>|<u_crit_le_budget>|<ok>`
- `G|footprint|<total>|<pass>|<fail>|<all_ok>`
- `R|qrec4_total|<bytes>|<bits>|<count>`
- `R|qrec4_m4_m10_total|<bytes>|<bits>|<count>`
- `R|json_m4_m10_total|<bytes>|<bits>|<count>`
- `R|delta_m4_m10_qrec4_minus_json_bytes|<delta_bytes>|<delta_basis_points_x100>|<unit_note>`
- `R|determinism|<qir2_double_run_eq>|<elf_double_run_eq>|<receipt_double_run_eq>|<trace_off_eq_trace_on>`
- `R|scope|OBS_WALLCLOCK_EXCLUDED_FROM_HPUB|COVERED_DOMAIN|no_general_proof|no_global_completeness`
- `T|<audit_count>|<footprint_count>|<dep_count>|<qrec4_total_bytes>|<delta_bytes>|<all_ok>`

### pe32sim-v1 (`m17-pe32plus-sim.qrec4`, target `PE32PLUS`, COVERED_DOMAIN)
- `C|pe32plus|PE32PLUS|pe32plus_x86_64_sim|<dcc_req_kv>|<seal_reserve>|<w_gate>|<R_profile>|COVERED_DOMAIN`
- `R|dep|<lid>|<file>|<bytes>|<sha3_384>|<present>|<digest_ok>|<schema_ok>` (one per m4..m16 dependency; no redundant hash lines)
- `G|dep_check|<total>|<ok>|<fail>|<all_ok>`
- `V|POS|<id>|<src>|<qir2_bytes>|<qir2_sha3>|<pe_bytes>|<pe_sha3>|<l2_status>|<l2_exit>|<native_exit>|<h0>|<u>|<tau>|<s_crit>|<seal_reserve>|<s_le_tau_le_u>|<ok>`
- `G|positive|<total>|<pass>|<fail>|<all_ok>`
- `V|TRAP|<id>|<qir2_bytes>|<qir2_sha3>|<pe_bytes>|<pe_sha3>|<l2_status>|<l2_error>|<native_exit>|<trap_ok>|<seal_reserve>|<seal_unchanged>|<state_unchanged>|<ok>`
- `G|runtime_trap|<total>|<pass>|<fail>|<all_ok>`
- `X|<gate_id>|<rejected>|<observed>|<no_binary_emitted>|<ok>`
- `G|validator_gate|<total>|<pass>|<fail>|<all_ok>`
- `R|cross_target_parity|<ref>|<elf_ref>|<pe_ref>|<covered>|<match>|<all_ok>`
- `R|determinism|<qir2_double_run_eq>|<pe_double_run_eq>|<receipt_double_run_eq>|<trace_off_eq_trace_on>`
- `R|scope|SIMEMP_sufficiency_only|COVERED_DOMAIN|no_general_proof|no_global_completeness`
- `T|<positive>|<runtime_trap>|<validator_gate>|<total>|<pass>|<fail>|<all_ok>`

### boccard-v1 (`m18-boc-card-v1.qrec4`, target `BOCCARD`, COVERED_DOMAIN)
- Canonical `BOC_Card` v1 contract: `Qnv2/BOC_Card_v1_SPEC.md` (fixed 12-column `C|` row, closed `mode`/`outcome`, monotone `dcc_req` meet, `t_phys_proj` strictly `none`/`uncal_l1_excl`, dependency acyclicity).
- `C|boccard|BOCCARD|boc_card_v1_contract|<dcc_req_kv>|<seal_reserve>|<w_gate>|<R_profile>|COVERED_DOMAIN`
- `R|dep|<lid>|<file>|<bytes>|<sha3_384>|<present>|<digest_ok>|<schema_ok>` (one per m4..m17 dependency; no redundant hash lines)
- `G|dep_check|<total>|<ok>|<fail>|<all_ok>`
- `M|<id>|<src_receipt>|<src_field>|<mode>|<target_id>|<family>|<dcc_req_kv>|<deps_csv>|<u_budget>|<tau_span>|<steps>|<space_bytes>|<t_phys_proj>|<outcome>|<canonical_row_sha3>|<lossless>|<ok>` (historical `m8`/`m9` lossless mapping; source receipts untouched)
- `G|historical_map|<total>|<pass>|<fail>|<all_ok>`
- `V|MODE|<mode>|<canonical_row_sha3>|<validation>|<ok>` (all 4 modes: build/check/find/compose)
- `G|modes|<total>|<pass>|<fail>|<all_ok>`
- `V|MEET|<check_id>|<observed>|<ok>` (idempotent/commutative/associative/unset-top/profile-bind/conflict cases)
- `G|meet|<total>|<pass>|<fail>|<all_ok>`
- `V|DAG|<id>|<acyclic>|<all_resolved>|<ok>`
- `G|deps_dag|<total>|<pass>|<fail>|<all_ok>`
- `X|<gate_id>|<rejected>|<observed>|<no_binary_emitted>|<ok>`
- `G|fail_closed|<total>|<pass>|<fail>|<all_ok>`
- `R|boc_card_status|v1_LOCKED_CONTRACT|M18_BOC_CARD_V1|COVERED_DOMAIN_only|no_global_completeness`
- `R|determinism|<qir2_double_run_eq>|<receipt_double_run_eq>|<trace_off_eq_trace_on>`
- `R|scope|COVERED_DOMAIN|t_phys_excluded_from_H_pub|no_general_proof|no_global_completeness`
- `T|<historical_map>|<modes>|<meet>|<deps_dag>|<fail_closed>|<total>|<pass>|<fail>|<all_ok>`
## Axiom 13 / immutability
- Never overwrite committed receipt/candidate filenames in place. New format = new versioned filenames (`*.qrec4`).
- Sealed `m0..m10` JSON receipts remain immutable authoritative archives.
- `*.qrecord` (v3, REJECTED_EXPERIMENT) bytes remain immutable for audit.









## Verification evidence (V2-T27, BOCCARD / BOC_Card v1 contract & compatibility meet, COVERED_DOMAIN)
- Baseline: `f4e0137e97d60f42733f2638bc7a0d34a380b073`. Inputs: `m4..m17` `*.qrec4` only (14/14 validated, P|sha3-384, zero forbidden chars, no trailing LF, schema/order/cols). Historical `m8`/`m9` JSON read-only for lossless mapping. No mutation of old receipts/lemmas/status/hashes.
- Created `Qnv2/BOC_Card_v1_SPEC.md` (Axiom 13): fixed 12-column `C|` row; closed `mode={build,check,find,compose}`, `outcome={COVERED_DOMAIN,HOLE_FREE_CERT,UNRESOLVED,INCONCLUSIVE,BUDGET_EXHAUSTED,FALSIFIED}`; monotone `dcc_req` meet (`unset`=top, conflict=`REJECTION_BY_GATEWAY`); `t_phys_proj in {none,uncal_l1_excl}` with numeric/wall-clock forbidden in `H_pub`; dependency acyclicity; backwards compatibility note.
- Matrix (COVERED_DOMAIN only; no global completeness): historical mapping 2/2 (m8 proof_card, m9 boc_card lossless into canonical `C|` syntax); all 4 modes 4/4; monotone meet 9/9 (idempotent, commutative, associative, unset-top, exact `des0-ref-0` bind, conflict uncalibrated/calibrated, conflict alg_tag, conflict taint_strict, conflict absorbing); DAG `L1..L6 -> Theta1 -> K1` acyclic/resolved 1/1; fail-closed gates 9/9 REJECTION_BY_GATEWAY (unknown mode, unknown outcome, wrong col count, negative u_budget, negative space_bytes, conflicting dcc_req meet, wall-clock `1234ns` t_phys_proj leak, cyclic deps, missing dep ref; no artifact emitted).
- Determinism: receipt double-run byte-identical; TRACE_OFF==TRACE_ON (logical epoch 0). Qrecord v4 `boccard-v1`: UTF-8 no BOM/LF/no trailing LF/zero `{ } " %`/valid P|sha3-384; fail-closed structural validator 6/6.
- Total: 25/25 matrix pass, 0 fail (dep 14/14 separate). `m18-boc-card-v1.qrec4` 4741 B.
- BOC_Card status: v1 LOCKED CONTRACT (M18-BOC-CARD-V1) for future `m18+` receipts; pre-`m18` rows remain `TENTATIVE / UNFIXED` historical archive. `t_phys_proj` L1-only/uncalibrated/excluded from `H_pub`.
## Verification evidence (V2-T26, PE32PLUS / second native L1 target, COVERED_DOMAIN)
- Baseline: `44cf189311152ee86aff91b2ac44c1bfcac8dedc`. Inputs: `m4..m16` `*.qrec4` only (13/13 validated). QIR2_RECON_v1_1 read-only.
- Runtime: pure Python 3 stdlib QIR2 validator + direct raw-bytes PE32+ x86-64 emitter (minimal MZ/PE32+ headers, single import `KERNEL32.dll!ExitProcess`, `TimeDateStamp=0`, no linker/C/Rust/Wasm/toolchain) in temp dir (deleted). Native Windows execution.
- Matrix (COVERED_DOMAIN, SIMEMP sufficiency only, no global completeness): positive 8/8 PASS (L2==PE32+ exit H=0; cross-target parity L2 == ELF64(M11/M15) == PE32+(M17) on covered subset; S_crit<=tau<=U, seal_reserve=800). Mirrored M11: PASS_ARITH_DIV_EUC exit 34, PASS_BRANCH_LOOP exit 15, PASS_LOGIC_SHIFT exit 202, PASS_CMP_MUL exit 42. Mirrored M15: P_EXT_FRAME_LOAD_STORE exit 47, P_EXT_MOVE_ASSERT exit 9, P_EXT_BRANCH_ASSERT exit 7, P_EXT_ARITH_CHAIN exit 16.
- Runtime traps 5/5 PASS (native PE32+ exit 127, seal_reserve=800 unchanged): T_DIV_BAD_WITNESS, T_DIV_ZERO, T_WIDTH_OVERFLOW, T_ASSERT_FAIL, T_FRAME_OOB.
- Fail-closed gates 6/6 PASS (no binary emitted): G_OPCODE_GT_22, G_NONZERO_RES_U16, G_BAD_TRAILER_DIGEST, G_TAINT_SECRET_BR, G_TAINT_SECRET_ADDR, G_BUDGET_UREM_SHORTFALL.
- Determinism: QIR2 double-run byte-identical, PE32+ double-run byte-identical (TimeDateStamp=0), receipt double-run byte-identical; TRACE_OFF==TRACE_ON (logical epoch 0). Qrec4 fail-closed 6/6.
- P_gap (covered subset): reduced from 1 (ELF64-only) to 0 for the 8-case covered subset (ELF64+PE32+ both verified). Not a global completeness claim.
- Obs-only Windows native exec benchmark (EXCLUDED FROM H_pub): recorded in v2-t26 log only.
- Total: 19/19 matrix pass, 0 fail.
## Verification evidence (V2-T24, BOCBENCH / unified BOC_Card & footprint, COVERED_DOMAIN)
- Baseline: `d1103a3d014b8b5930c7fbb4435d7c131c22cc53`. Inputs: `m4..m15` `*.qrec4` only (12/12 validated). Archived m4..m10 JSON sizes read-only for delta comparison only.
- Unified BOC_Card audit: 12/12 receipts audited with exact honest `card_origin` (m4-m7 absent/pre-BOC; m8 embedded_proof_card; m9 embedded_boc_card; m10-m15 policy_header_only). No fields fabricated. `BOC_Card` remains `TENTATIVE / UNFIXED`.
- Exact footprint (integers only): 4 M11 ELF64 positive programs + 4 M15 ELF64 positive programs recorded (qir2/elf bytes+bits, code_insts, U/tau/S_crit, frame_bytes, seal_reserve=800, S_crit<=tau<=U sanity). Totals: qrec4 m4..m15 = 42707 B (341656 bits); m4..m10 qrec4 15876 B vs JSON 42227 B (delta -26351 B).
- Obs-only host perf benchmark (UNCALIBRATED, EXCLUDED FROM H_pub) recorded in `logs/v2-t24-m16-boc-bench.md` only (200 warmup-excluded iterations; median/min/max ns): qrec4 validate, qir2+ELF emit, WSL2 native exec, sha3-384/sha256 64B/1KB/4KB.
- Determinism: receipt double-run byte-identical; TRACE_OFF==TRACE_ON. Qrec4 fail-closed 6/6.
- Total: dep 12/12 + audit 12/12 + footprint 8/8 pass.
## Verification evidence (V2-T23, QIR2EXT / reconciled ops 13..=22, COVERED_DOMAIN)
- Baseline: `a695328e05e8a0022eb17b968d57494f6a3de5a7`. Inputs: `m4..m14` `*.qrec4` only (11/11 validated). `QIR2_RECON_v1_1.md` read-only.
- Runtime: pure Python 3 stdlib L2 reference interpreter + direct ELF64 x86-64 emitter/validator in temp dirs (deleted). WSL2 `/tmp/cdqn_des0_v2t23/` execution for native ELF64 (`sys_exit(60)`). No Wasm/C/Rust. No network calls (SEND/RECV modeled via bounded deterministic in-memory channel, explicit frame/epoch, no wall clock).
- Matrix (COVERED_DOMAIN, SIMEMP sufficiency only, no general proof/no global completeness): positive 9/9 PASS (ELF64 subset H=0 for ALLOC_FRAME/LOAD/STORE/MOVE/ASSERT_CONTRACT/BR/JMP/arith chain; typed-model positives for JOIN, ZOOM, HASH sha3-384, HASH blake3 non-secret, SEND/RECV; ops 13..22 covered; `S_crit<=tau<=U`, `seal_reserve=800` unchanged). Runtime traps 10/10 PASS (ASSERT_CONTRACT fail native 127, frame OOB native 127, invalid fid, cap exceeded, tainted LOAD/STORE offset -> E_TAINT_SECRET_ADDR, tainted blake3 HASH -> E_TAINT_QREUSE_FORBIDDEN, cross-tier HOLD / same-tier READ/WRITE / non-durable SYNC -> typed error; seal_reserve unchanged). Budget 2/2 PASS (u_rem/s_rem shortfall -> E_BUDGET_EXHAUSTED, no binary emitted, seal unchanged). Validator fail-closed 6/6 REJECT (opcode>22, nonzero inst flags/reserved, nonzero header flags, bad trailer alg/len/digest; no binary emitted).
- Determinism: QIR2 double-run byte-identical, ELF64 double-run byte-identical, receipt double-run byte-identical; TRACE_OFF==TRACE_ON (logical epoch 0, zero wall clock in H_pub, 4 obs-only channels isolated).
- Qrecord v4 qir2ext-v1: UTF-8 no BOM/LF/no trailing LF/zero `{ } " %`/valid P sha3-384; fail-closed validator 6/6 reject.
- Total: 27/27 pass, 0 fail.
## Verification evidence (V2-T22, RECON / des0.1)
- Baseline: `4a51c996d0e26e9d7b4882fb3cc84b99ef2eb420`. Inputs: `m4..m13` `*.qrec4` only (10/10 validated). QIR2_SPEC.md and m2 addendum read-only.
- Created `Qnv2/QIR2_RECON_v1_1.md` (new versioned spec, Axiom 13; no mutation of QIR2_SPEC.md). Canonical opcode table 0..=22: 23/23 unique, zero collision, `0..=12` identical to QIR2_SPEC.md, `JOIN=17`, `ASSERT_CONTRACT=22`; M7-L4 drift recorded as superseded alias note.
- Cost reconciliation: ALLOC_FRAME/L1 historical M7(1,1,1)/M9(12,12,1) both satisfy Theta1 invariant; canonical future frame-aware binding = `alloc_base+tier_lat[tier]` (M9 model) when frame-allocation modeled. Tier schema: hold=0, cross-tier d>=1, sync-to-NVM_SYNC=2400000 dominates DRAM; M6-L3 symmetric read/write residual recorded (not mutated).
- Fail-closed rules recorded: unknown opcode >22, duplicate opcode, negative/zero runtime cost where prohibited, non-durable SYNC target -> reject.
- Determinism: receipt double-run byte-identical; TRACE_OFF==TRACE_ON (logical epoch 0). Qrec4 fail-closed 6/6.
- Total: 38/38 pass, 0 fail.
## Verification evidence (V2-T21, K1 / COVERED_DOMAIN)
- Baseline: `7f74dd24834e4f5a82ac7d0267374eeb7c8bff82`. Inputs: `m4..m12` `*.qrec4` only (9/9 validated). No redundant dep-hash lines.
- Runtime: pure Python 3 stdlib bounded DAG evaluator in temp dir (deleted). No Wasm/C/Rust, no live LLM/network calls (proposals modeled as deterministic bounded unverified candidates behind SIMEMP gateway).
- Matrix (COVERED_DOMAIN, no general proof/no global completeness): accepted topologies 5/5 (serial, diamond/join, fan-out/fan-in, mixed accepted proposals, replay-idempotent op_id) with strict `(u_rem,s_rem)` decrement, halting, `S_crit<=tau<=U` at every transition, `ΔB_principal=W_gate+Work(E)`. Fail-closed 19/19: implicit deps, cycle, taint BR/LOAD offset/blake3 Q(reuse), uncalibrated Q(reuse) admission, frame OOB/double-free/cap exceeded, DIV_EUC bad witness/div-zero/width overflow, u_rem/s_rem deficit (gateway + mid-run), stale epoch, open breaker -> typed reject; seal_reserve=800 unchanged; no partial state commit by failing op; W_gate billed once per op_id (replay idempotent, no double charge).
- Determinism: case double-run identical, receipt double-run byte-identical; TRACE_OFF==TRACE_ON (logical epoch, zero wall clock in H_pub, 4 obs-only channels isolated).
- Qrecord v4 k1-v1: UTF-8 no BOM/LF/no trailing LF/zero `{ } " %`/valid P sha3-384; fail-closed validator 6/6 reject.
- Total: 24/24 pass, 0 fail.
## Verification evidence (V2-T20, Theta2 / COVERED_DOMAIN)
- Baseline: `4d997b1f3b180b60f32b9731d0ca5c09498f5b77`. Inputs: `m4..m11` `*.qrec4` only (8/8 validated). M2 `m2-des0-1.json` read-only historical cross-check only (23670 B, sha3-384:50c791292a1aef8bc24afa817c4a5a58b653be78897f1b4f3819a0b4f7e7510e6e0f4646dfd567788cc145b96fd94812, 482 checks, 0 counterexamples).
- Runtime: pure Python 3 stdlib finite sweep in temp dir (deleted). No Wasm/C/Rust.
- Matrix (COVERED_DOMAIN, no general proof/no global completeness): cold Q(bypass) 8/8 (O(1) contractions, zero mem-bus, decoupled from tau_U/tau_t calibration, holds under uncalibrated); Q(reuse)/Theta2(2) crossover sweep 147/147 (exact integer, kappa_dcc/kappa_t in [1,64] incl preset 2,4; boundary at threshold reject / threshold+1 admit under qualified profile; uncalibrated des0-ref-0 rejects Q(reuse) lookup-advantage = REJECTION_BY_GATEWAY); Qcc taint gate 4/4 (blake3+Secret => E_TAINT_QREUSE_FORBIDDEN, fail-closed); batching gain 7/7 (k in {1,2,4,8,16,32,64} vs NVM_SYNC=2400000, monotone per-item amortized saving when k>1, exact U_op+U_move accounting); codec 3-term 8/8 (admit iff total < baseline, break-even rejects); tier Price_tier monotonicity 47/47 (hold=0, cross-tier d>=1, sync-to-NVM dominates DRAM, S_crit<=tau<=U preserved); M6-L3 symmetric read/write residual recorded (not mutated).
- Determinism: receipt double-run byte-identical; TRACE_OFF==TRACE_ON (logical epoch, zero wall clock in H_pub, 4 obs-only channels isolated).
- Qrecord v4 theta2-v1: UTF-8 no BOM/LF/no trailing LF/zero `{ } " %`/valid P sha3-384; fail-closed validator 6/6 reject.
- Total: 221/221 pass, 0 fail.
## Verification evidence (V2-T19, Theta3 / SIMEMP sufficiency only)
- Baseline: `6b5542f8fb492c7c56cdbae8d8ed7183ee5a7b3d`. Inputs: `m4..m10` `*.qrec4` only (7/7 validated: digest/schema/zero forbidden chars/no trailing LF/column checks). M3 `m3-qir2-elf64.json` read-only historical cross-check only (8/8 pass).
- Runtime: pure Python 3 stdlib probe + ELF64 x86-64 emitter/validator in temp dirs (deleted). WSL2 `/tmp/cdqn_des0_v2t19/` execution for native ELF64 (`sys_exit(60)`).
- Matrix (COVERED_DOMAIN, SIMEMP sufficiency only, no global completeness): positive 4/4 PASS (covers QIR2 ops 0..12 including BR/JMP bounded loop and DIV_EUC witness; H=0 L2 exit == native exit, exact `S_crit <= tau <= U`, `seal_reserve=800` unchanged); runtime-trap 3/3 PASS (bad DIV_EUC witness/div0/width overflow -> L2 typed trap + native non-zero 127, state/seal unchanged); budget 2/2 PASS (u_rem/s_rem shortfall -> L2 typed trap, no binary emitted, state/seal unchanged); validator fail-closed 14/14 REJECT (bad magic/version/alg_tag/reserved header+flags/inst bit7/res:u16/op>22/reserved op 13..22/length mismatch/bad trailer alg/digest_len/SHA3-384/taint Secret on BR), no binary emitted.
- Determinism: QIR2 double-run byte-identical, ELF64 double-run byte-identical, receipt deterministic; TRACE_OFF==TRACE_ON (logical epoch, zero wall clock in H_pub, 4 obs-only channels isolated).
- Qrecord v4 theta3-v1: UTF-8 no BOM/LF/no trailing LF/zero `{ } " %`/valid P sha3-384; fail-closed validator 6/6 reject (unknown tag, wrong col count, out-of-order, trailing LF, padded whitespace, bad digest).
## Verification evidence (V2-T18)
- Generator: pure Python 3 stdlib, direct positional emission (no JSON flattening, no dotted-path). Temp dir deleted after generation.
- 7/7 `H=0` semantic equivalence vs sealed JSON oracles (counts/bounds/totals/card metrics/error codes/ops/pcs/expected/observed/replay hashes/all_pass).
- 7/7 zero forbidden chars (`{ } " %`), no BOM/CR/trailing LF, valid `P|sha3-384` digest.
- 7/7 deterministic replay (double-run byte-identical).
- 6/6 fail-closed validator per receipt (unknown tag, wrong col count, out-of-order, trailing LF, padded whitespace, bad digest) = 42/42 rejections.
- Size/tokens (all smaller): m4 3456->1118 (-67.65%), m5 5990->1596 (-73.36%), m6 4335->1630 (-62.40%), m7 5373->1354 (-74.80%), m8 4370->1316 (-69.89%), m9 5545->1936 (-65.09%), m10 13158->6926 (-47.36%); TOTAL 42227->15876 (-62.40% bytes, -63.02% lex tokens).
