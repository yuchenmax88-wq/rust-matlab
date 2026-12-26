//! Private version-2 native mixed workspace: real locked database and first-party
//! physical sources, no legacy placeholder equation, enrollment, or record execution.
use super::native_physics::{BIND_LIMIT, LIMIT, LOCK_LIMIT, encode_assets, field};
use crate::{
    Database, Result,
    physics::{CANONICAL_ARITHMETIC, PHYSICS_LIMIT, Physics, PhysicsRun},
    report::quote,
};
use std::collections::{BTreeMap, BTreeSet};
pub const MIXED_HEADER: &str = "ruat-workbench-physics 2";
pub const CANONICAL_MIXED_HEADER: &str = "ruat-workbench-physics 3";
pub const CANONICAL_MIXED_LIMIT: usize = LIMIT + 512;
const CANONICAL_GENERAL_HEADER: &str = "ruat-mixed-bindings 4\nprofile native-oriented-scalars\nsolver native-unified-default\narithmetic canonical-npn-expm1-fma-v1\n";
const CANONICAL_METER_HEADER: &str = "ruat-mixed-bindings 4\nprofile native-oriented-with-meters\nsolver native-unified-default\narithmetic canonical-npn-expm1-fma-v1\n";
const AUTHOR_LINEAGE: &str = "author\n";
const LINEAGE_LIMIT: usize = 256;
const M1_HEADER: &str =
    "ruat-mixed-bindings 1\nprofile mixed-M1-six-branch\nsolver native-unified-default\n";
const GENERAL_HEADER: &str =
    "ruat-mixed-bindings 2\nprofile native-oriented-scalars\nsolver native-unified-default\n";
const METER_HEADER: &str =
    "ruat-mixed-bindings 3\nprofile native-oriented-with-meters\nsolver native-unified-default\n";
// The original reader promised exactly this M1 layout. Preserve that restriction and
// its inspect/encode bytes by projecting all supported devices through the same path.
const M1_KEYS: [&str; 12] = [
    "clock:step",
    "clock:end",
    "R:X:Y:resistance",
    "Rs:X:G:resistance",
    "L:X:G:inductance",
    "L:X:G:initial-current",
    "C:Y:G:capacitance",
    "C:Y:G:initial-voltage",
    "D:Y:G:saturation-current",
    "D:Y:G:thermal-voltage",
    "D:Y:G:max-newton-iterations",
    "F:X:G:sense:Y:G:transconductance",
];
pub struct MixedWorkspace<'a> {
    profile: &'static str,
    lineage: Option<&'a str>,
    database: &'a str,
    deck: &'a str,
    map: &'a str,
    db: Database,
    model: Physics,
}
impl<'a> MixedWorkspace<'a> {
    /// Pack or revalidate from frozen assets. No solve, path resolution or mutation.
    pub fn pack(database: &'a str, deck: &'a str, map: &'a str) -> Result<Self> {
        Self::pack_with_lineage(database, deck, map, None)
    }
    /// Explicit new authoring; never inferred by the v2 pack/read path.
    pub fn pack_canonical(database: &'a str, deck: &'a str, map: &'a str) -> Result<Self> {
        Self::pack_with_lineage(database, deck, map, Some(AUTHOR_LINEAGE))
    }
    fn pack_with_lineage(
        database: &'a str,
        deck: &'a str,
        map: &'a str,
        lineage: Option<&'a str>,
    ) -> Result<Self> {
        if database.len() > LOCK_LIMIT || deck.len() > PHYSICS_LIMIT || map.len() > BIND_LIMIT {
            return Err("mixed workspace asset limit".into());
        }
        let canonical = lineage.is_some();
        if let Some(value) = lineage {
            if !valid_lineage(value) || !deck.starts_with("ruat-physics 3\n") {
                return Err("P_ARITHMETIC_PROFILE invalid canonical mixed deck or lineage".into());
            }
        } else if !deck.starts_with("ruat-physics 2\n") {
            return Err("mixed workspace requires a native v2 physical deck".into());
        }
        let model = Physics::parse(deck)?;
        if canonical != model.canonical_source_identity().is_some() {
            return Err("P_ARITHMETIC_PROFILE mixed source and wrapper differ".into());
        }
        let topology = model.native_lock_facts()?;
        let mut facts = topology.values;
        let general = if canonical {
            CANONICAL_GENERAL_HEADER
        } else {
            GENERAL_HEADER
        };
        let meters = if canonical {
            CANONICAL_METER_HEADER
        } else {
            METER_HEADER
        };
        let (profile, rows) = if let Some(s) =
            (!canonical).then(|| map.strip_prefix(M1_HEADER)).flatten()
        {
            if !topology.meter_contract.is_empty()
                || topology.ground != "G"
                || topology.nodes != "X Y"
                || facts.len() != M1_KEYS.len()
                || M1_KEYS.iter().any(|key| !facts.contains_key(*key))
            {
                return Err("legacy M1 profile topology mismatch".into());
            }
            ("mixed-M1-six-branch", s)
        } else if let Some((s, profile)) = map
            .strip_prefix(general)
            .map(|s| (s, "native-oriented-scalars"))
            .or_else(|| {
                map.strip_prefix(meters)
                    .map(|s| (s, "native-oriented-with-meters"))
            })
        {
            if (profile == "native-oriented-scalars") != topology.meter_contract.is_empty() {
                return Err(
                    "current-meter projects require the explicit meter binding profile".into(),
                );
            }
            let topology_header = format!("ground {}\nnodes {}\n", topology.ground, topology.nodes);
            (
                profile,
                s.strip_prefix(&topology_header)
                    .ok_or("native lock reference node or nodes differ")?
                    .strip_prefix(&topology.meter_contract)
                    .ok_or("native lock current-meter terminals or ordered declarations differ")?,
            )
        } else {
            return Err("unrecognized bindings profile or solver".into());
        };
        let db = Database::parse(database)?;
        let mut used = BTreeSet::new();
        if db.0.len() != facts.len() {
            return Err("required: exactly one distinct scalar record per mixed quantity".into());
        }
        let rows = rows
            .strip_suffix('\n')
            .ok_or("unrecognized bindings profile or solver")?;
        for row in rows.split('\n') {
            let (key, id) = row
                .split_once(' ')
                .ok_or("missing mixed parameter record")?;
            let expected = facts
                .remove(key)
                .ok_or("unknown or repeated oriented parameter")?;
            if !used.insert(id) {
                return Err("parameter revision reused across distinct physical quantities".into());
            }
            let record = db.0.get(id).ok_or("missing exact parameter revision")?;
            let mut parts = BTreeMap::new();
            record.bind("input", &mut parts)?;
            let part = parts
                .get("input")
                .filter(|_| parts.len() == 1)
                .ok_or("mixed lock requires one scalar record, not a device/card")?;
            if !expected.matches_record(part.value, &part.symbol)? {
                return Err(format!(
                    "locked value/unit differs from parsed physical parameter: {key}"
                ));
            }
        }
        if !facts.is_empty() || used.len() != db.0.len() {
            return Err("missing or unused mixed parameter lock".into());
        }
        Ok(Self {
            profile,
            lineage,
            database,
            deck,
            map,
            model,
            db,
        })
    }
    pub fn open(raw: &'a str) -> Result<Self> {
        if raw.len() > LIMIT {
            return Err("mixed workspace too large".into());
        }
        let mut rest = raw
            .strip_prefix(MIXED_HEADER)
            .and_then(|s| s.strip_prefix('\n'))
            .ok_or("unknown mixed workspace version")?;
        let db = field(&mut rest, "locked-database", LOCK_LIMIT)?;
        let deck = field(&mut rest, "native-physics", PHYSICS_LIMIT)?;
        let map = field(&mut rest, "mixed-bindings", BIND_LIMIT)?;
        if rest != "end\n" {
            return Err("unexpected mixed workspace assets".into());
        }
        Self::pack(db, deck, map)
    }
    /// Read only an explicitly versioned canonical mixed wrapper. Legacy
    /// feedback continues to call the old-only open() above.
    pub fn open_canonical(raw: &'a str) -> Result<Self> {
        if raw.len() > CANONICAL_MIXED_LIMIT {
            return Err("canonical mixed workspace too large".into());
        }
        let mut rest = raw
            .strip_prefix(CANONICAL_MIXED_HEADER)
            .and_then(|s| s.strip_prefix('\n'))
            .ok_or("unknown canonical mixed workspace version")?;
        let db = field(&mut rest, "locked-database", LOCK_LIMIT)?;
        let deck = field(&mut rest, "native-physics", PHYSICS_LIMIT)?;
        let map = field(&mut rest, "mixed-bindings", BIND_LIMIT)?;
        let lineage = field(&mut rest, "lineage", LINEAGE_LIMIT)?;
        if rest != "end\n" {
            return Err("unexpected canonical mixed workspace assets".into());
        }
        let value = Self::pack_with_lineage(db, deck, map, Some(lineage))?;
        if value.encode() != raw {
            return Err("noncanonical mixed source framing refused".into());
        }
        Ok(value)
    }
    pub fn encode(&self) -> String {
        if let Some(lineage) = self.lineage {
            return encode_assets(
                CANONICAL_MIXED_HEADER,
                [
                    ("locked-database", self.database),
                    ("native-physics", self.deck),
                    ("mixed-bindings", self.map),
                    ("lineage", lineage),
                ],
            );
        }
        encode_assets(
            MIXED_HEADER,
            [
                ("locked-database", self.database),
                ("native-physics", self.deck),
                ("mixed-bindings", self.map),
            ],
        )
    }
    /// Explicit source-only migration: original parameter records stay intact,
    /// new arithmetic and new source identity; no numerical review is copied.
    pub fn migrate_canonical(raw: &str) -> Result<String> {
        let old = MixedWorkspace::open(raw)?;
        let original_body = old
            .deck
            .strip_prefix("ruat-physics 2\n")
            .ok_or("missing original native v2 deck")?;
        let deck = format!("ruat-physics 3\narithmetic {CANONICAL_ARITHMETIC}\n{original_body}");
        let map = if let Some(rows) = old.map.strip_prefix(M1_HEADER) {
            // Old M1 was already strictly validated to this topology.
            format!("{CANONICAL_GENERAL_HEADER}ground G\nnodes X Y\n{rows}")
        } else if let Some(rest) = old.map.strip_prefix(GENERAL_HEADER) {
            format!("{CANONICAL_GENERAL_HEADER}{rest}")
        } else if let Some(rest) = old.map.strip_prefix(METER_HEADER) {
            format!("{CANONICAL_METER_HEADER}{rest}")
        } else {
            return Err("unrecognized original native binding profile".into());
        };
        let predecessor = crate::content_digest::addressed("physics-locked-v2", raw);
        let lineage = format!("predecessor legacy-v2 {predecessor}\nlegacy-result-not-replayed\n");
        Ok(MixedWorkspace::pack_with_lineage(old.database, &deck, &map, Some(&lineage))?.encode())
    }
    fn canonical_identity(&self) -> String {
        crate::content_digest::addressed("physics-locked-v3", &self.encode())
    }
    pub(super) fn original_deck_and_lock(&self) -> (&'a str, &'a str) {
        (self.deck, self.map)
    }
    pub fn database_bytes(&self) -> &'a str {
        self.database
    }
    pub fn inspect(&self) -> Result<String> {
        if let Some(lineage) = self.lineage {
            let source = self
                .model
                .canonical_source_identity()
                .ok_or("P_ARITHMETIC_PROFILE canonical source absent")?;
            return Ok(format!(
                concat!(
                    r#"{{"format":{},"profile":{},"physics_format":"ruat-physics 3","solver":"native-unified-default","#,
                    r#""arithmetic":{},"source_identity":{},"project_identity":{},"lineage":{},"lineage_authenticated":false,"#,
                    r#""checked_scalar_locks":{},"manifest":{},"database":{},"executed":false,"external_record_input":false,"numerical_status":"unchecked"}}"#
                ),
                quote(CANONICAL_MIXED_HEADER),
                quote(self.profile),
                quote(CANONICAL_ARITHMETIC),
                quote(source),
                quote(&self.canonical_identity()),
                quote(lineage),
                self.db.0.len(),
                quote(self.map),
                self.db.inspect(None)?,
            ));
        }
        Ok(format!(
            r#"{{"format":{},"profile":{},"physics_format":"ruat-physics 2","solver":"native-unified-default","checked_scalar_locks":{},"manifest":{},"database":{},"executed":false,"external_record_input":false,"numerical_status":"unchecked"}}"#,
            quote(MIXED_HEADER),
            quote(self.profile),
            self.db.0.len(),
            quote(self.map),
            self.db.inspect(None)?
        ))
    }
    pub(super) fn model(&self) -> &Physics {
        &self.model
    }
    pub fn run_native(&self) -> Result<PhysicsRun> {
        let mut run = self.model.simulate()?;
        if self.lineage.is_some() {
            run.bind_canonical_lock(&self.canonical_identity())?;
        }
        Ok(run)
    }
}
fn valid_lineage(value: &str) -> bool {
    if value == AUTHOR_LINEAGE {
        return true;
    }
    let Some(id) = value
        .strip_prefix("predecessor legacy-v2 ")
        .and_then(|v| v.strip_suffix("\nlegacy-result-not-replayed\n"))
    else {
        return false;
    };
    id.len() == 64
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
