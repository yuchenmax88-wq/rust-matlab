//! Explicit, self-contained native physics workspace. No path resolution, record
//! ingress, graph execution or automatic simulation while opening or migrating.
use super::{Asset, Engine, EngineeringProject};
use crate::{
    Result,
    physics::{PHYSICS_LIMIT, Physics, PhysicsRun},
    report::quote,
    units::Unit,
};
use std::{collections::BTreeSet, fmt::Write};

pub const HEADER: &str = "ruat-workbench-physics 1";
pub const LOCK_LIMIT: usize = 256 * 1024;
pub const BIND_LIMIT: usize = 8192;
pub const LIMIT: usize = LOCK_LIMIT + PHYSICS_LIMIT + BIND_LIMIT + 256;
const LABEL: &str = "ruat-branch-bindings 1";

/// Standard CRC-32 (ISO-HDLC) detects accidental transport damage, not forgery.
pub(super) fn crc(bytes: &[u8]) -> u32 {
    let mut n = u32::MAX;
    for b in bytes {
        n ^= u32::from(*b);
        for _ in 0..8 {
            n = (n >> 1) ^ ((0u32.wrapping_sub(n & 1)) & 0xedb88320);
        }
    }
    !n
}
pub(super) fn field<'a>(s: &mut &'a str, key: &str, cap: usize) -> Result<&'a str> {
    let (line, body) = s.split_once('\n').ok_or("missing native asset framing")?;
    let mut w = line.split(' ');
    if w.next() != Some(key) {
        return Err("missing, duplicate or reordered native asset".into());
    }
    let n = w.next().ok_or("missing length")?;
    if n.len() > 7 || n.starts_with('0') || !n.bytes().all(|b| b.is_ascii_digit()) {
        return Err("invalid native asset length".into());
    }
    let n = n.parse::<usize>().map_err(|_| "bad native asset length")?;
    let check = w.next().ok_or("missing CRC32")?;
    if w.next().is_some()
        || n == 0
        || n > cap
        || check.len() != 8
        || !check
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err("native asset header refused".into());
    }
    let v = body.get(..n).ok_or("truncated native asset")?;
    if crc(v.as_bytes()) != u32::from_str_radix(check, 16).map_err(|_| "invalid CRC32")? {
        return Err("native asset CRC32 differs".into());
    }
    *s = body[n..]
        .strip_prefix('\n')
        .ok_or("missing native asset separator")?;
    Ok(v)
}

/// The physical source and the exact bytes of the model-only v1 locked
/// equation are retained. Each primary physical branch parameter is checked
/// against a declared alias+record revision from the compiled legacy snapshot.
pub struct NativePhysicsProject<'a> {
    legacy: &'a str,
    deck: &'a str,
    bindings: &'a str,
    physics: Physics,
    basis: EngineeringProject,
}
impl<'a> NativePhysicsProject<'a> {
    pub fn migrate(legacy: &'a str, deck: &'a str, bindings: &'a str) -> Result<Self> {
        if legacy.len() > LOCK_LIMIT || deck.len() > PHYSICS_LIMIT || bindings.len() > BIND_LIMIT {
            return Err("native workspace asset limit".into());
        }
        let basis = EngineeringProject::open(legacy)?;
        if basis.assets().iter().count() != 1 || basis.assets().get(Asset::Model).is_none() {
            return Err("only a model-only v1 lock is supported".into());
        }
        let Engine::Locked(lock) = &basis.engine else {
            return Err("native workspace requires a version-locked equation".into());
        };
        let inputs = lock.bindings_for_inspection();
        if inputs.is_empty() || inputs.len() > 32 {
            return Err("expected 1..32 locked aliases".into());
        }
        if !deck.starts_with("ruat-physics 1\n")
            || deck
                .lines()
                .skip(1)
                .filter_map(|l| l.split('#').next()?.split_whitespace().next())
                .any(|k| {
                    !matches!(
                        k,
                        "ground"
                            | "node"
                            | "time"
                            | "voltage"
                            | "resistor"
                            | "capacitor"
                            | "inductor"
                    )
                })
        {
            return Err("unsupported native deck profile (explicit v1 V/R/L/C only)".into());
        }
        let physics = Physics::parse(deck)?;
        let bs = bindings
            .strip_suffix('\n')
            .ok_or("binding manifest final LF")?;
        let mut it = bs.lines();
        if it.next() != Some(LABEL) {
            return Err("unsupported native branch binding manifest".into());
        }
        let mut branches = BTreeSet::new();
        let mut aliases = BTreeSet::new();
        for l in it {
            let w: Vec<_> = l.split(' ').collect();
            let [branch, from, to, kind, alias, record] = w.as_slice() else {
                return Err(
                    "expected branch, oriented endpoints, kind, alias and exact record revision"
                        .into(),
                );
            };
            if !branches.insert(*branch) {
                return Err("duplicate branch binding".into());
            }
            let b = inputs
                .iter()
                .find(|b| b.name == *alias)
                .ok_or("unknown locked alias")?;
            let provenance = b.provenance.as_ref().ok_or("missing locked provenance")?;
            if provenance.record != *record {
                return Err("branch record revision mismatch".into());
            }
            let (v, unit) = physics.native_branch_parameter(branch, from, to, kind)?;
            let u = Unit::parse(&b.unit)?;
            if !u.matches_ordinary_linear(Unit::parse(unit)?) || u.to_si(b.value)? != v {
                return Err("branch value or engineering unit differs from locked input".into());
            }
            aliases.insert(*alias);
        }
        if branches.is_empty()
            || branches.len() != physics.native_branch_count()
            || aliases.len() != inputs.len()
        {
            return Err("all primary branch values and locked aliases must be covered".into());
        }
        Ok(Self {
            legacy,
            deck,
            bindings,
            physics,
            basis,
        })
    }
    pub fn open(raw: &'a str) -> Result<Self> {
        if raw.len() > LIMIT {
            return Err("native workspace too large".into());
        }
        let mut rest = raw
            .strip_prefix(HEADER)
            .and_then(|s| s.strip_prefix('\n'))
            .ok_or("unsupported native workspace version")?;
        let legacy = field(&mut rest, "locked-workbench", LOCK_LIMIT)?;
        let deck = field(&mut rest, "native-physics", PHYSICS_LIMIT)?;
        let bindings = field(&mut rest, "branch-bindings", BIND_LIMIT)?;
        if rest != "end\n" {
            return Err("unexpected or trailing native workspace assets".into());
        }
        Self::migrate(legacy, deck, bindings)
    }
    pub fn encode(&self) -> String {
        encode_assets(
            HEADER,
            [
                ("locked-workbench", self.legacy),
                ("native-physics", self.deck),
                ("branch-bindings", self.bindings),
            ],
        )
    }
    pub fn legacy_bytes(&self) -> &str {
        self.legacy
    }
    pub fn inspect(&self) -> Result<String> {
        Ok(format!(
            r#"{{"format":{},"physics_format":"ruat-physics 1","profile":"native-v1-VRLC","binding_scope":"primary-branch-values-only","bound_branches":{},"manifest":{},"locked_inputs":{},"integrator_and_initial_conditions":"deck-local","external_record_input":false,"executed":false,"numerical_status":"unchecked"}}"#,
            quote(HEADER),
            self.physics.native_branch_count(),
            quote(self.bindings),
            self.basis.binding_page(0)?
        ))
    }
    /// The only execution operation. The old equation/observations never run.
    pub fn run_native(&self) -> Result<PhysicsRun> {
        self.physics.simulate()
    }
}

pub(super) fn encode_assets<const N: usize>(header: &str, assets: [(&str, &str); N]) -> String {
    let mut s = format!("{header}\n");
    for (k, v) in assets {
        let _ = writeln!(s, "{k} {} {:08x}\n{v}", v.len(), crc(v.as_bytes()));
    }
    s.push_str("end\n");
    s
}
