# Qrecord v2b - Canonical Text Grammar (CANDIDATE)

Status `CANDIDATE` (Axiom 13). No locked serialization, no global completeness claim, no compression algorithm or external compression tool. This is an alternative text receipt form, not a replacement for sealed canonical JSON receipts.

Modes:
- **Bespoke L6 mode (v2b-L6):** scoped to `L6` (`des0.1/m9-l6`), compact row/contract encoding. `L6` remains `RECEIPT_VERIFIED (M9-L6)`.
- **Generic mode (v2b-generic):** lossless envelope for any canonical-minified JSON receipt (`m4`?`m10` / `L??L?, ??` currently covered). It carries the canonical JSON body verbatim with source/hash binding and a payload `#h_pub`; it is larger than JSON (overhead), not a compression format. Decode must reproduce the sealed canonical JSON bytes exactly.

Encoding: UTF-8, LF only, no BOM, no trailing newline. Rows are in order with single ASCII spaces; a trailing `<text>` consumes the rest of the line. Payload is `lines[0:-1]` joined by `\n` with no trailing newline. Final line is `#h_pub: sha3-384:<hex>`, lowercase SHA3-384 of the payload UTF-8 bytes. `#schema` stores the schema prefix without `-receipt-v1`. Decoding must reproduce the sealed JSON object exactly (147 leaves; canonical JSON = UTF-8 sorted-key `json.dumps(..., sort_keys=True, separators=(",",":"), ensure_ascii=False)`, 5545 bytes). Flags `0|1` decode to false/true; decimal fields are exact integers.

Rows:

- `#schema: <prefix> | alg: <alg_tag> | cases: <totals.cases> | pass: <totals.cases-totals.failures> | fail: <totals.failures>`
- `#boc_card: <mode> | <target_id> | <family> | u: <u_budget> | tau: <duration.tau_span> | s: <duration.steps> | space: <space_bytes>`
- `M <profile_code> <calibration_code> <alg_code> <lemma_code> <all_pass> <boc_status_code>`
- `C <claim>`; `S <lemma_code>` (must equal `M` lemma code; resolves contract lemma name and statement)
- `K <alloc_base> <drop> <load> <store> <tier_lat.DRAM> <tier_lat.L1> <step_accounting>`
- `X <cases> <valid_cases> <invalid_cases> <wraparound_cases> <oob_op_rejects> <zero_uninit_checks> <memory_unchanged_on_reject> <covered_domain> <failures> <domain>`
- `A <cases> <rejects> <boundary_ok> <covered_domain> <failures>`
- `O <cases> <rejects> <covered_domain> <failures> <reject_codes_map>`
- `Q <cases> <rejects> <boundary_ok> <memory_unchanged_on_reject> <covered_domain> <failures> <reject_codes_map>`; `reject_codes_map` maps contract error codes to integer counts
- `T <cases> <covered_domain> <failures>`
- `B <frame_cap_enforced><taint_strict><zero_uninit> <deps> <outcome_code> <tphys_code>`; `deps` is `-` for empty or a JSON string array; `dcc_req.alg_tag`/`calibration` resolve from `M`
- `D <diag_rules_code>` resolves `observation_only_diagnostic_channel_rules`; `V <od_code>` resolves `observation_only_diagnostics`
- `R <trace_off_eq_trace_on_bytes> <hashes_identical> <sha3_off_hex> <sha3_on_hex|=> <sha256_off_hex> <sha256_on_hex|=>`; restore `sha3-384:`/`sha-256:` prefixes; `=` copies the corresponding `_off` value
- `E <error_code> <op_code> <pc> <expected_map> <observed_map> <remedy_code>`; one row per error sorted by expanded full error code
- `#h_pub: sha3-384:<hex>`

Maps are `{K1:V1,K2:V2}`, fields comma-separated, sorted ascending by predicate/error code. Expected/observed map keys are contract `pred` codes and values decode by the scalar rule: `T`=true, `F`=false, digits=exact integer, `P`=Public, `S`=Secret, else literal string. Reject-code map keys are contract `error_code` codes. The sealed M9-L6 field `lemma_statement_verbatim_from_LEMMAS_DES0_1_md` carries the prefix `Statement (to verify): `; contract `lemma.L6.statement` preserves that field byte-for-byte, while the committed `L6` statement body in `Qnv2/LEMMAS_DES0_1.md` is identical after that prefix.

## Generic mode (`v2b-generic`, lossless canonical-JSON envelope)

Used for `L??L?` and `??` (`m4`?`m10`) as an alternative verifiable text receipt. The canonical JSON body is carried verbatim (single line, minified, UTF-8) and MUST byte-equal the sealed source JSON.

Rows (in order):

- `#qrecord: v2b-generic`
- `#source_json: <filename>`
- `#schema: <schema>`
- `#json_bytes: <decimal byte length>`
- `#json_sha3_384: sha3-384:<hex>` (of canonical JSON bytes)
- `#json_sha256: sha-256:<hex>` (of canonical JSON bytes)
- `#body: canonical-json`
- `<canonical JSON bytes as one UTF-8 line>`
- `#h_pub: sha3-384:<hex>` (SHA3-384 of payload UTF-8 bytes; payload = all preceding lines joined by `\n`, no trailing newline)

Verification (redo tests): decode body, assert `canon(obj) == body_bytes == sealed JSON bytes`, assert source hashes match, assert `#h_pub` matches payload, then re-run receipt invariants (`all_pass==true`, no nonzero failure fields, replay hash equality where present, schema-specific totals/status). For `??` also assert `status==RECEIPT_VERIFIED`, `conditional==true`, covered-domain totals.

## Contract (`v2b`, scoped to `des0.1/m9-l6`)

```json
{"alg":{"s3":"sha3-384"},"boc_status":{"t":"TENTATIVE / UNFIXED"},"calibration":{"u":"uncalibrated"},"diag_rules":{"DR0":{"causal_event":"logical event record using logical epoch/index only (epoch is logical; zero wall clock inside H_pub / canonical payload).","channels":["metrics","error","opt_in_trace","causal_event"],"error":"typed record {code, pc, op, expected, observed, remedy}.","metrics":"counters/gauges (e.g., case counts, ok/overflow counts).","observation_only":"MUST NOT affect H_pub, U, tau, S, budgets, verdict, or canonical receipt bytes.","opt_in_trace":"opt-in trace records (disabled by default for canonical replay comparisons).","replay_rule":"enabling/disabling observation-only diagnostics must not change canonical receipt bytes or H_pub."}},"error_code":{"AB":"E_ALLOC_BOUNDS","BE":"E_BUDGET_EXHAUSTED","DF":"E_DOUBLE_FREE","FC":"E_FRAME_CAP_EXCEEDED","FO":"E_FRAME_OOB","IF":"E_INVALID_FID","TS":"E_TAINT_SECRET_ADDR","UF":"E_USE_AFTER_FREE"},"lemma":{"L6":{"name":"L6_Frame_Bounds_Zero_Uninit_Safety","statement":"Statement (to verify): frame/register/const-pool accesses are bounds-checked against declared caps; uninitialized or out-of-range access is fail-closed (reject/trap), never undefined read."}},"od":{"OD0":{"causal_epoch_logical":0,"channels":["metrics","error","opt_in_trace","causal_event"],"demo":{"epoch_logical_only":0,"trace_channel_entries":{"causal_event":1,"error":0,"metrics":1,"opt_in_trace":1},"trace_on_affects_canonical":false},"trace_affects_canonical":false,"wall_clock_in_h_pub":false}},"op":{"AF":"ALLOC_FRAME","DR":"DROP","LD":"LOAD"},"outcome":{"CD":"COVERED_DOMAIN"},"pred":{"P02":"0<bytes<=","P08":"bytes","P09":"cap","P11":"fid","P12":"fid_known","P13":"fid_live","P14":"frame_cap","P15":"frame_len","P16":"live","P17":"live_bytes","P18":"live_bytes+cap<=","P19":"off","P20":"off+ceil(w/8)<=","P21":"off>=","P26":"s_rem","P27":"s_rem>=","P30":"taint_off","P31":"u_rem","P32":"u_rem>=","P33":"w"},"profile":{"r0":"des0-ref-0"},"remedy":{"R01":"choose 0<bytes<=cap or drop frames/raise frame_cap","R02":"clamp/check offset and width within frame bounds","R03":"do not access a dropped frame","R04":"drop a live frame only once","R05":"drop frames or raise frame_cap","R08":"increase budgets or reduce work","R16":"use Public offset (branchless/masked form for secret data)","R18":"use a live allocated fid"},"tphys":{"U1":"uncalibrated (L1-only, excluded from H_pub)"}}
```
