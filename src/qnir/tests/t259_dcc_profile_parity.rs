use std::path::PathBuf;
use std::process::Command;

fn manifest() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")) }
fn qnir_py() -> PathBuf { manifest().join("..").join("qnir-py").join("qnir_ref.py") }
fn bhat_rs() -> PathBuf { manifest().join("src").join("bhat.rs") }

fn run_py(script: &str) -> String {
    let out = Command::new("python").arg("-c").arg(script).output().expect("run python");
    assert!(out.status.success(), "python failed: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).expect("utf8")
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Row {
    input: String,
    name: String,
    gateway: u64,
    enc_max: u32,
    may_emit: bool,
    s_max: u64,
    trip_ceiling: u32,
    c_max: u64,
    f_max: u64,
    charges_all_four_1_to_16: bool,
}

fn parse_rows(s: &str) -> Vec<Row> {
    let mut rows = Vec::new();
    for line in s.lines() {
        let line = line.trim();
        if line.is_empty() { continue; }
        let p: Vec<&str> = line.split('|').collect();
        assert_eq!(p.len(), 10, "bad line: {line}");
        rows.push(Row {
            input: p[0].to_string(),
            name: p[1].to_string(),
            gateway: p[2].parse().unwrap(),
            enc_max: p[3].parse().unwrap(),
            may_emit: p[4] == "True" || p[4] == "true" || p[4] == "1",
            s_max: p[5].parse().unwrap(),
            trip_ceiling: p[6].parse().unwrap(),
            c_max: p[7].parse().unwrap(),
            f_max: p[8].parse().unwrap(),
            charges_all_four_1_to_16: p[9] == "True" || p[9] == "true" || p[9] == "1",
        });
    }
    rows
}

fn extract_rust_profile(src: &str, input: &str) -> Option<Row> {
    // Find match arm for this input name in profile_for_name.
    // Arm shape: "name" | "alias" => (enc_max, may_emit, s_max, c_max, f_max, trip_ceiling, "canonical"),
    let needle = format!("\"{}\"", input);
    for line in src.lines() {
        if !line.contains(&needle) || !line.contains("=> (") { continue; }
        let start = line.find("=> (").unwrap() + 4;
        let end = line[start..].find(')').unwrap() + start;
        let inner = &line[start..end];
        let parts: Vec<String> = inner
            .split(',')
            .map(|x| x.trim().trim_end_matches("u32").trim_end_matches("u64").trim().to_string())
            .collect();
        if parts.len() != 7 { continue; }
        let enc_max: u32 = parts[0].parse().ok()?;
        let may_emit = parts[1] == "true";
        let s_max: u64 = parts[2].parse().ok()?;
        let c_max: u64 = parts[3].parse().ok()?;
        let f_max: u64 = parts[4].parse().ok()?;
        let trip_ceiling: u32 = parts[5].parse().ok()?;
        let canonical = parts[6].trim_matches('"').to_string();
        // gateway/charge are function constants: gateway 20, base_charge() => [0u64;17] with 1..=16 = 4.
        let has_gateway_20 = src.contains("gateway: 20,");
        let has_base_charge = src.contains("charge: base_charge(),");
        let has_charge_4 = src.contains("charge[tag as usize] = 4;") && src.contains("for tag in 1..=16u64");
        let has_charge_0 = src.contains("let mut charge = [0u64; 17];");
        let charges_ok = has_gateway_20 && has_base_charge && has_charge_4 && has_charge_0;
        return Some(Row {
            input: input.to_string(),
            name: canonical,
            gateway: 20,
            enc_max,
            may_emit,
            s_max,
            trip_ceiling,
            c_max,
            f_max,
            charges_all_four_1_to_16: charges_ok,
        });
    }
    None
}

#[test]
fn dcc_profile_table_rust_matches_python() {
    let names = [
        "qir-prof-golden-2",
        "qir-prof-golden-1",
        "qir-prof-ext-containers-1",
        "qir-prof-ext-calls-1",
        "qir-prof-ext-bootstrap-1",
        "qir-prof-bootstrap-1",
        "qir-prof-pure-1",
        "qir-prof-strict-1",
        "qir-prof-pure-strict-1",
        "qir-prof-loop-1",
    ];

    let py_path = qnir_py();
    let py_path_s = py_path.to_string_lossy().replace('\\', "/");
    let script = format!(
        r#"
import importlib.util
spec = importlib.util.spec_from_file_location('qnir_ref', r'{py_path_s}')
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
names = {names:?}
base_ops = ["CONST","CLOAD","TUPLE","FIELD","ADD","SUB","MUL","DIV","MOD","CMP","BR","JMP","OBS","PROMOTE","EMIT","HALT"]
for n in names:
    p = m.profile_for_name(n)
    if p is None:
        print(f"{{n}}|NONE|0|0|False|0|0|0|0|False")
        continue
    charges = p["charges"]
    ok = all(charges.get(m.CLASS_OF[op]) == 4 for op in base_ops) and len(set(charges.values())) == 1 and list(set(charges.values()))[0] == 4
    print(f"{{n}}|{{p['name']}}|{{p['gateway']}}|{{p['enc_max']}}|{{p['may_emit']}}|{{p['s_max']}}|{{p['trip_ceiling']}}|{{p['c_max']}}|{{p['f_max']}}|{{ok}}")
"#,
        py_path_s = py_path_s,
        names = names,
    );
    let py_rows = parse_rows(&run_py(&script));
    assert_eq!(py_rows.len(), names.len());

    let rs_src = std::fs::read_to_string(bhat_rs()).expect("read bhat.rs");

    // Golden_profile() constant must match golden-2.
    assert!(rs_src.contains("name: \"qir-prof-golden-2\".to_string(),"));
    assert!(rs_src.contains("gateway: 20,"));
    assert!(rs_src.contains("trip_ceiling: 1,"));
    assert!(rs_src.contains("s_max: 4096,"));
    assert!(rs_src.contains("enc_max: 2,"));
    assert!(rs_src.contains("may_emit: true,"));
    assert!(rs_src.contains("c_max: 8,"));
    assert!(rs_src.contains("f_max: 64,"));

    for (i, name) in names.iter().enumerate() {
        let py = &py_rows[i];
        assert_eq!(&py.input, name);
        assert_ne!(py.name, "NONE", "python missing profile {name}");
        let rs = extract_rust_profile(&rs_src, name).unwrap_or_else(|| panic!("rust missing profile {name} in bhat.rs"));
        assert_eq!(rs.name, py.name, "name mismatch for {name}");
        assert_eq!(rs.gateway, py.gateway, "gateway mismatch for {name}");
        assert_eq!(rs.enc_max, py.enc_max, "enc_max mismatch for {name}");
        assert_eq!(rs.may_emit, py.may_emit, "may_emit mismatch for {name}");
        assert_eq!(rs.s_max, py.s_max, "s_max mismatch for {name}");
        assert_eq!(rs.trip_ceiling, py.trip_ceiling, "trip_ceiling mismatch for {name}");
        assert_eq!(rs.c_max, py.c_max, "c_max mismatch for {name}");
        assert_eq!(rs.f_max, py.f_max, "f_max mismatch for {name}");
        assert!(rs.charges_all_four_1_to_16, "rust base_charge() shape mismatch for {name}");
        assert!(py.charges_all_four_1_to_16, "python charges not all-4 for base opcodes for {name}");
    }

    // Negative: unknown name refused on both sides.
    assert!(!rs_src.contains("\"qir-prof-nope\""));
    let py_none = run_py(&format!(
        "import importlib.util\nspec=importlib.util.spec_from_file_location('qnir_ref', r'{py_path_s}')\nm=importlib.util.module_from_spec(spec); spec.loader.exec_module(m)\nprint(m.profile_for_name('qir-prof-nope') is None)"
    ));
    assert_eq!(py_none.trim(), "True");
}
