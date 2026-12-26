//! M2: real RUAT CLI, frozen synthetic reference, no external runtime.
//! See validation/fixtures/g2_mixed_m2/CONTRACT.md for scope and replay.
#[path = "support/strict_json.rs"]
mod strict_json;
use std::{collections::BTreeMap, fs, path::PathBuf, process::Command};
use strict_json::Json;

const DATA: &str = "validation/fixtures/g2_mixed_m2";
const HEADER: &str = "time_s,kind,label,a,b,c,voltage_V,voltage_b_V,current_a_A,current_b_A,current_c_A,power_absorbed_W";
const LABELS: [&str; 5] = ["C", "L", "Rbase", "Rd", "S"];
const ENDS: [(&str, &str); 5] = [("X", "G"), ("X", "G"), ("X", "G"), ("X", "Y"), ("Y", "G")];
const EVENTS: [f64; 2] = [0.00007337, 0.00024361];
const E0: f64 = 5e-6;
const C: f64 = 1e-5;
const L: f64 = 1e-3;

fn finite(s: &str) -> f64 {
    let v: f64 = s.parse().unwrap();
    assert!(v.is_finite());
    v
}
fn jnum(j: &Json, key: &str) -> f64 {
    j.number_at(key).unwrap()
}
fn jstr<'a>(j: &'a Json, key: &str) -> &'a str {
    j.get(key).unwrap().string().unwrap()
}
fn fixture(file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(DATA)
        .join(file)
}
fn conduct(on: bool) -> f64 {
    1. / 220. + if on { 1. / 8. } else { 0. }
}
fn energy(v: f64, i: f64) -> f64 {
    (C * v * v + L * i * i) / 2.
}
fn bound(k: &str, x: f64, lim: f64) -> Result<(), String> {
    if x.abs() <= lim {
        Ok(())
    } else {
        Err(format!("{k}: |{x:e}| exceeds {lim:e}"))
    }
}
fn veq(dv: f64, di: f64) -> f64 {
    assert!(dv.is_finite() && di.is_finite());
    dv.abs().max(10. * di.abs())
}

// Build the sampling axis without reading simulator outputs or the reference.
fn axis(grid: usize) -> Vec<f64> {
    let samples = 320 << grid;
    let step = 2f64.powi(-19 - grid as i32);
    let mut times: Vec<_> = (0..=samples)
        .map(|k| k as f64 * step)
        .chain(EVENTS)
        .collect();
    times.sort_by(f64::total_cmp);
    assert!(times.windows(2).all(|s| s[0] < s[1]));
    times
}
#[derive(Clone, Copy)]
struct Reference {
    t: f64,
    on: bool,
    v: f64,
    i: f64,
    loss: f64,
}
fn references(gate: &Json) -> BTreeMap<u64, Reference> {
    let src = include_str!("../validation/fixtures/g2_mixed_m2/reference.csv");
    let mut lines = src.lines();
    assert_eq!(
        lines.next(),
        Some("time_s,closed,expm_V,expm_A,DOP853_V,DOP853_A,DOP853_loss_J")
    );
    let mut data = BTreeMap::new();
    for (k, l) in lines.enumerate() {
        let r: Vec<_> = l.split(',').collect();
        assert_eq!(r.len(), 7);
        let t = finite(r[0]);
        let v = finite(r[2]);
        let i = finite(r[3]);
        let loss = finite(r[6]);
        let on = (EVENTS[0]..EVENTS[1]).contains(&t);
        assert_eq!(r[1], if on { "1" } else { "0" });
        bound(
            "expm/DOP853",
            veq(v - finite(r[4]), i - finite(r[5])),
            jnum(gate, "odes_agree_Veq"),
        )
        .unwrap();
        bound("oracle loss vs energy", loss - (E0 - energy(v, i)), 1e-13).unwrap();
        assert_eq!(data.len(), k);
        assert!(
            data.insert(t.to_bits(), Reference { t, on, v, i, loss })
                .is_none()
        );
    }
    let expected = axis(2);
    assert_eq!(data.len(), expected.len());
    assert!(expected.iter().all(|t| data.contains_key(&t.to_bits())));
    data
}

struct Scratch(PathBuf);
impl Scratch {
    fn new(name: &str) -> Self {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("ruat-m2-{name}-{}-{now}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
    fn invoke(&self, name: &str) -> (std::process::Output, PathBuf) {
        let out = self.0.join(name);
        assert!(!out.exists());
        let output = Command::new(env!("CARGO_BIN_EXE_ruat"))
            .arg("physics")
            .arg(fixture(&format!("{name}.physics")))
            .arg(&out)
            .output()
            .unwrap();
        (output, out)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[derive(Debug, Clone, Default)]
struct Frame {
    t: f64,
    storage: f64,
    loss: f64,
    balance: f64,
    nodes: [f64; 2],
    v: [f64; 5],
    i: [f64; 5],
    p: [f64; 5],
}
struct Run {
    frames: Vec<Frame>,
    summary: Json,
}
fn collect(scratch: &Scratch, name: &str, events: usize) -> Run {
    let (proc, out) = scratch.invoke(name);
    assert_eq!(
        proc.status.code(),
        Some(3),
        "{name}: {}",
        String::from_utf8_lossy(&proc.stdout)
    );
    let summary = Json::parse(&fs::read_to_string(out.join("result.json")).unwrap());
    assert_eq!(
        summary,
        Json::parse(std::str::from_utf8(&proc.stdout).unwrap())
    );
    assert_eq!(jstr(&summary, "status"), "unchecked");
    assert_eq!(jstr(&summary, "format"), "ruat-physics 2");
    let solver = summary.get("solver").unwrap();
    assert_eq!(jstr(solver, "method"), "unified_mna");
    for f in ["switch_events", "switch_transitions"] {
        assert_eq!(jnum(solver, f), events as f64);
    }
    let waves = fs::read_to_string(out.join("waveforms.csv")).unwrap();
    let mut wl = waves.lines();
    let header: Vec<_> = wl.next().unwrap().split(',').collect();
    let col = |x| header.iter().position(|&h| h == x).unwrap();
    let (t, e, l, b) = (
        col("time_s"),
        col("E_storage_J"),
        col("E_resistor_J"),
        col("E_balance_J"),
    );
    let mut index = BTreeMap::new();
    let mut frames = Vec::new();
    for line in wl {
        let vals: Vec<_> = line.split(',').map(finite).collect();
        assert_eq!(vals.len(), header.len());
        assert!(
            index.insert(vals[t].to_bits(), frames.len()).is_none(),
            "duplicate time in {name}"
        );
        frames.push(Frame {
            t: vals[t],
            storage: vals[e],
            loss: vals[l],
            balance: vals[b],
            ..Frame::default()
        });
    }
    assert!(!frames.is_empty() && frames.windows(2).all(|w| w[0].t < w[1].t));
    assert_eq!(frames.len() as f64, jnum(&summary, "samples"));
    let audit = fs::read_to_string(out.join("audit.csv")).unwrap();
    let mut lines = audit.lines();
    assert_eq!(lines.next(), Some(HEADER));
    let mut seen = vec![[false; 7]; frames.len()];
    for line in lines {
        let r: Vec<_> = line.split(',').collect();
        assert_eq!(r.len(), 12);
        let k = index[&finite(r[0]).to_bits()];
        let row = &mut frames[k];
        let slot = match r[1] {
            "node" => {
                let j = ["X", "Y"].iter().position(|&s| s == r[2]).unwrap();
                row.nodes[j] = finite(r[6]);
                j
            }
            "branch" => {
                let j = LABELS.iter().position(|&s| s == r[2]).unwrap();
                assert_eq!((r[3], r[4]), ENDS[j]);
                assert!(r[5].is_empty());
                row.v[j] = finite(r[6]);
                row.i[j] = finite(r[8]);
                row.p[j] = finite(r[11]);
                j + 2
            }
            x => panic!("unrecognized audit kind {x}"),
        };
        assert!(
            !std::mem::replace(&mut seen[k][slot], true),
            "duplicate {} at {}",
            r[2],
            r[0]
        );
    }
    assert!(
        seen.iter().all(|s| s.iter().all(|&x| x)),
        "missing node or branch in {name}"
    );
    Run { frames, summary }
}

struct Limits<'a> {
    grid: usize,
    gate: &'a Json,
}
impl Limits<'_> {
    fn by_grid(&self, k: &str) -> f64 {
        self.gate.array(k)[self.grid].number()
    }
    fn scalar(&self, k: &str) -> f64 {
        jnum(self.gate, k)
    }
}
fn switch_equations(f: &Frame, on: bool, lim: f64) -> Result<(), String> {
    let x = f.v[0];
    let arm = if on { x / 8. } else { 0. };
    let y = if on { 0. } else { x };
    bound("X equals capacitor voltage", f.nodes[0] - x, lim)?;
    bound("Y potential", f.nodes[1] - y, lim)?;
    bound(
        "switch constitutive law",
        veq(f.v[4] - y, f.i[4] - arm),
        lim,
    )?;
    bound(
        "Rd constitutive law",
        veq(f.v[3] - (x - y), f.i[3] - arm),
        lim,
    )
}
fn screen(f: &Frame, r: Reference, lim: &Limits) -> Result<f64, String> {
    bound("time", f.t - r.t, lim.scalar("axis_error_s"))?;
    let state = veq(f.v[0] - r.v, f.i[1] - r.i);
    bound("state", state, lim.by_grid("state_Veq_per_grid"))?;
    // Test actual topology against *actual* state as well as external reference.
    switch_equations(f, r.on, lim.scalar("algebraic_Veq"))?;
    let arm = if r.on { r.v / 8. } else { 0. };
    let y = if r.on { 0. } else { r.v };
    let vref = [r.v, r.v, r.v, r.v - y, y];
    let iref = [-r.i - conduct(r.on) * r.v, r.i, r.v / 220., arm, arm];
    for j in 0..5 {
        bound(
            LABELS[j],
            veq(f.v[j] - vref[j], f.i[j] - iref[j]),
            lim.by_grid("full_branch_Veq_per_grid"),
        )?;
        bound(
            "branch power",
            f.p[j] - f.v[j] * f.i[j],
            lim.scalar("power_W"),
        )?;
    }
    bound("net power", f.p.iter().sum(), lim.scalar("power_W"))?;
    bound("X KCL", f.i[..4].iter().sum(), lim.scalar("kcl_A"))?;
    bound("Y KCL", f.i[3] - f.i[4], lim.scalar("kcl_A"))?;
    let (e, eref) = (energy(f.v[0], f.i[1]), energy(r.v, r.i));
    for err in [e - eref, E0 + f.storage - eref] {
        bound("stored energy", err, lim.by_grid("storage_J_per_grid"))?;
    }
    bound(
        "accumulated heat",
        f.loss - r.loss,
        lim.by_grid("integrated_loss_J_per_grid"),
    )?;
    for err in [f.balance, e - E0 + f.loss] {
        bound(
            "energy defect",
            err,
            lim.by_grid("energy_defect_J_per_grid"),
        )?;
    }
    Ok(state)
}
fn whole_grid(run: &Run, refs: &BTreeMap<u64, Reference>, lim: &Limits) -> f64 {
    let grid = axis(lim.grid);
    assert_eq!(run.frames.len(), grid.len());
    let mut maxerr: f64 = 0.;
    let mut heat = 0.;
    for (k, (&t, f)) in grid.iter().zip(&run.frames).enumerate() {
        let r = refs[&t.to_bits()];
        maxerr = maxerr.max(
            screen(f, r, lim).unwrap_or_else(|why| panic!("M2 grid {}, t={t:e}: {why}", lim.grid)),
        );
        if k > 0 {
            let prev = &run.frames[k - 1];
            // Integrate using topology on the open interval, not the post-switch row.
            let g = conduct(refs[&grid[k - 1].to_bits()].on);
            heat += 0.5 * (f.t - prev.t) * g * (prev.v[0].powi(2) + f.v[0].powi(2));
        }
        bound("event-split quadrature", f.loss - heat, 1e-13).unwrap();
    }
    let last = refs[&grid.last().unwrap().to_bits()];
    let s = &run.summary;
    bound(
        "final energy",
        jnum(s, "final_stored_energy_j") - energy(last.v, last.i),
        lim.by_grid("storage_J_per_grid"),
    )
    .unwrap();
    bound(
        "final loss",
        jnum(s.get("energy_ledger_j").unwrap(), "resistor_absorbed") - last.loss,
        lim.by_grid("integrated_loss_J_per_grid"),
    )
    .unwrap();
    for (key, lim) in [
        ("max_kcl_a", lim.scalar("kcl_A")),
        ("max_abs_power_balance_w", lim.scalar("power_W")),
        (
            "max_abs_energy_defect_j",
            lim.by_grid("energy_defect_J_per_grid"),
        ),
    ] {
        let v = jnum(s, key);
        assert!(v >= 0.);
        bound(key, v, lim).unwrap();
    }
    maxerr
}

#[test]
fn mixed_m2_waveforms_events_conservation_and_refinement() {
    let contract = Json::parse(include_str!(
        "../validation/fixtures/g2_mixed_m2/contract.json"
    ));
    let gate = contract.get("criteria").unwrap();
    let refs = references(gate);
    let tmp = Scratch::new("grids");
    let mut prev = None;
    let mut fine = None;
    for grid in 0..3 {
        let run = collect(&tmp, &format!("g{grid}"), 2);
        let err = whole_grid(&run, &refs, &Limits { grid, gate });
        if let Some(prior) = prev {
            assert!(err * 1.5 <= prior, "M2 refinement: {prior:e} -> {err:e}");
        }
        prev = Some(err);
        if grid == 2 {
            fine = Some(run);
        }
    }
    let f = fine.unwrap();
    let perm = collect(&tmp, "perm", 2);
    assert_eq!(perm.frames.len(), f.frames.len());
    for (a, b) in f.frames.iter().zip(&perm.frames) {
        assert_eq!(a.t, b.t);
        for j in 0..5 {
            bound(
                "permutation",
                veq(a.v[j] - b.v[j], a.i[j] - b.i[j]),
                jnum(gate, "permutation_Veq"),
            )
            .unwrap();
        }
        bound("permutation energy", a.storage - b.storage, 1e-13).unwrap();
    }
    for (j, evt) in EVENTS.iter().enumerate() {
        let left = collect(&tmp, &format!("left{}", j + 1), j);
        let idx = f.frames.binary_search_by(|r| r.t.total_cmp(evt)).unwrap();
        let (a, b) = (left.frames.last().unwrap(), &f.frames[idx]);
        bound("left stop", a.t - evt, jnum(gate, "axis_error_s")).unwrap();
        bound(
            "event stored states",
            veq(a.v[0] - b.v[0], a.i[1] - b.i[1]),
            jnum(gate, "left_right_state_Veq"),
        )
        .unwrap();
        for e in [
            energy(a.v[0], a.i[1]) - energy(b.v[0], b.i[1]),
            a.loss - b.loss,
        ] {
            bound("event energy", e, jnum(gate, "left_right_E_J")).unwrap();
        }
        switch_equations(a, j == 1, jnum(gate, "algebraic_Veq")).unwrap();
        switch_equations(b, j == 0, jnum(gate, "algebraic_Veq")).unwrap();
        assert!((b.i[4] - a.i[4]).abs() >= jnum(gate, "switch_current_jump_A_min"));
    }
}

#[test]
fn mixed_m2_bad_schedule_refused_without_writing_result() {
    let tmp = Scratch::new("refusal");
    let (proc, out) = tmp.invoke("invalid");
    assert_eq!(proc.status.code(), Some(2));
    assert!(!out.exists());
    let s = Json::parse(std::str::from_utf8(&proc.stdout).unwrap());
    assert_eq!(jstr(&s, "status"), "error");
    assert!(jstr(&s, "message").contains("P_SWITCH_SCHEDULE"));
}

#[test]
fn mixed_m2_checker_rejects_wrong_state_event_side_and_heat() {
    let contract = Json::parse(include_str!(
        "../validation/fixtures/g2_mixed_m2/contract.json"
    ));
    let gate = contract.get("criteria").unwrap();
    let limits = Limits { grid: 2, gate };
    let refs = references(gate);
    let tmp = Scratch::new("mutants");
    let run = collect(&tmp, "g2", 2);
    let f = run.frames.iter().find(|f| f.t == EVENTS[0]).unwrap();
    let r = refs[&f.t.to_bits()];
    screen(f, r, &limits).unwrap();
    for (which, reason) in [
        (0, "state:"),
        (1, "switch constitutive law:"),
        (2, "accumulated heat:"),
    ] {
        let mut bad = f.clone();
        match which {
            0 => bad.i[1] += 0.001,
            1 => bad.i[4] = 0.,
            _ => bad.loss += 1e-8,
        };
        let error = screen(&bad, r, &limits).unwrap_err();
        assert!(error.starts_with(reason), "{error}");
    }
}
