//! Versioned component records. A device revision is always selected and reviewed as a unit.
use crate::{
    Result,
    catalog::{Part, Provenance},
    identifier,
    report::quote,
    units::{ParameterUnit, Unit, validate_value},
    validation::finite_decimal,
};
use std::collections::BTreeMap;
use std::fmt::Write;

pub const DATABASE_LIMIT: usize = 4 * 1024 * 1024;
const HEADER: &str = "id\trevision\tvalue\tunit\treview\tsource\tconditions";
const AUDIT: &str = "\treviewer\tevidence";
const DECISIONS: &str = "record\tdecision\treviewer\tevidence";
const PINNED_DECISIONS: &str = "record\ttarget_sha256_v1\tdecision\treviewer\tevidence";

struct Parameter {
    value: f64,
    symbol: String,
    unit: ParameterUnit,
}

pub(crate) struct Record {
    id: String,
    revision: u32,
    raw: String,
    symbol: String,
    parameters: BTreeMap<String, Parameter>,
    source: String,
    meta: Provenance,
}

fn valid_text(s: &str) -> bool {
    !s.trim().is_empty() && !s.contains(char::is_control)
}

fn parameter(raw: &str, symbol: &str) -> Result<Parameter> {
    let value = finite_decimal(raw)?;
    let parsed = Unit::parse(symbol)?;
    validate_value(symbol, value)?;
    Ok(Parameter {
        value,
        symbol: symbol.into(),
        unit: parsed.parameter_unit(),
    })
}

impl Record {
    fn parse(row: &str, audited: bool) -> Result<Self> {
        if row.len() > 1024 {
            return Err("row exceeds 1024 bytes".into());
        }
        let fields: Vec<_> = row.split('\t').collect();
        let [id, rev, raw, symbol, review, source, conditions, tail @ ..] = fields.as_slice()
        else {
            return Err("missing columns".into());
        };
        let revision = rev.parse::<u32>().map_err(|_| "invalid revision")?;
        if !identifier(id) || revision == 0 || revision.to_string() != *rev {
            return Err("invalid ID or revision".into());
        }
        if !matches!(*review, "demo" | "pending" | "reviewed" | "rejected") {
            return Err("invalid review status".into());
        }
        if !valid_text(source) || !valid_text(conditions) {
            return Err("invalid source or conditions".into());
        }
        let audit = match (audited, tail) {
            (false, []) | (true, ["", ""]) if *review != "rejected" => None,
            (true, [who, why])
                if matches!(*review, "reviewed" | "rejected")
                    && valid_text(who)
                    && valid_text(why) =>
            {
                Some((who.to_string(), why.to_string()))
            }
            _ => return Err("invalid reviewer, evidence or column count".into()),
        };
        let mut parameters = BTreeMap::new();
        if *symbol == "device" {
            for field in raw.split(';') {
                let (name, rest) = field.split_once('=').ok_or("expected field=value:unit")?;
                let (value, unit) = rest.split_once(':').ok_or("expected field unit")?;
                if !identifier(name) || parameters.len() >= 32 {
                    return Err("invalid field name or more than 32 fields".into());
                }
                if parameters
                    .insert(name.into(), parameter(value, unit)?)
                    .is_some()
                {
                    return Err(format!("duplicate field {name}"));
                }
            }
        } else {
            parameters.insert(String::new(), parameter(raw, symbol)?);
        }
        Ok(Self {
            id: id.to_string(),
            revision,
            raw: raw.to_string(),
            symbol: symbol.to_string(),
            parameters,
            source: source.to_string(),
            meta: Provenance {
                record: format!("{id}@{rev}"),
                review: review.to_string(),
                conditions: conditions.to_string(),
                audit,
            },
        })
    }
    fn schema(&self) -> impl Iterator<Item = (&str, ParameterUnit)> {
        self.parameters.iter().map(|(k, p)| (k.as_str(), p.unit))
    }
    /// Domain and lengths are part of this v1 contract. Target identity is
    /// local authored content, not the database file or a reviewer identity.
    fn pending_subject_pin(&self) -> Result<String> {
        if self.meta.review != "pending" {
            return Err(format!("{} is not pending", self.meta.record));
        }
        let rev = self.revision.to_string();
        let mut data = b"ruat.database.pending-record.v1\0".to_vec();
        for field in [
            &self.id,
            &rev,
            &self.raw,
            &self.symbol,
            &self.meta.review,
            &self.source,
            &self.meta.conditions,
        ] {
            data.extend_from_slice(&(field.len() as u64).to_be_bytes());
            data.extend_from_slice(field.as_bytes());
        }
        let mut hex = String::with_capacity(64);
        for byte in crate::content_digest::sha256(&data) {
            let _ = write!(hex, "{byte:02x}");
        }
        Ok(hex)
    }
    pub(crate) fn bind(&self, slot: &str, parts: &mut BTreeMap<String, Part>) -> Result<()> {
        if self.meta.review == "rejected" {
            return Err(format!("rejected record {}", self.meta.record));
        }
        for (name, p) in &self.parameters {
            let id = if name.is_empty() {
                slot.to_owned()
            } else {
                format!("{slot}.{name}")
            };
            parts.insert(
                id,
                Part {
                    value: p.value,
                    symbol: p.symbol.clone(),
                    source: self.source.clone(),
                    provenance: Some(self.meta.clone()),
                },
            );
        }
        Ok(())
    }
    fn json(&self) -> String {
        let parameters = self
            .parameters
            .iter()
            .map(|(name, p)| {
                format!(
                    r#"{{"field":{},"value":{},"unit":{}}}"#,
                    quote(name),
                    p.value,
                    quote(&p.symbol)
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(
            r#"{{"source":{},"parameters":[{parameters}]{}}}"#,
            quote(&self.source),
            self.meta.json_fields()
        )
    }
}

/// Local index keyed by exact ID@revision. Batch operations produce a separate
/// validated file image; the original database is never mutated.
pub struct Database(pub(crate) BTreeMap<String, Record>);
impl Database {
    pub fn parse(text: &str) -> Result<Self> {
        if text.len() > DATABASE_LIMIT {
            return Err("database too large".into());
        }
        let mut lines = text.trim_start_matches('\u{feff}').lines();
        let header = lines.next().ok_or("missing header")?;
        let audited = header.strip_prefix(HEADER) == Some(AUDIT);
        if !audited && header != HEADER {
            return Err(format!("expected {HEADER}"));
        }
        let mut index = BTreeMap::new();
        for (i, row) in lines.enumerate() {
            let record =
                Record::parse(row, audited).map_err(|e| format!("database row {}: {e}", i + 2))?;
            let key = record.meta.record.clone();
            if index.insert(key.clone(), record).is_some() {
                return Err(format!("duplicate {key}"));
            }
        }
        if index.is_empty() {
            return Err("empty database".into());
        }
        let mut schemas = BTreeMap::new();
        for record in index.values() {
            if let Some(prev) = schemas.insert(&record.id, record)
                && prev.schema().ne(record.schema())
            {
                return Err(format!("field or unit changed for {}", record.id));
            }
        }
        Ok(Self(index))
    }

    pub(crate) fn encode_rows<'a>(records: impl Iterator<Item = &'a Record> + Clone) -> String {
        let audited = records.clone().any(|r| r.meta.audit.is_some());
        let mut out = HEADER.to_owned();
        if audited {
            out.push_str(AUDIT)
        }
        out.push('\n');
        for r in records {
            let _ = write!(
                out,
                "{}\t{}\t{}\t{}\t{}\t{}\t{}",
                r.id, r.revision, r.raw, r.symbol, r.meta.review, r.source, r.meta.conditions
            );
            if audited {
                if let Some((who, why)) = &r.meta.audit {
                    let _ = write!(out, "\t{who}\t{why}");
                } else {
                    out.push_str("\t\t")
                }
            }
            out.push('\n');
        }
        out
    }

    pub fn inspect(&self, key: Option<&str>) -> Result<String> {
        let rows = match key {
            Some(k) => self
                .0
                .get(k)
                .ok_or_else(|| format!("missing record {k}"))?
                .json(),
            None => self
                .0
                .values()
                .map(Record::json)
                .collect::<Vec<_>>()
                .join(","),
        };
        Ok(format!(
            r#"{{"schema":1,"status":"ok","records":[{rows}]}}"#
        ))
    }

    /// Show the exact authored cells and the database record in the same read
    /// as its pin, so a reviewer can bind a decision to the data inspected.
    pub fn inspect_review_target(&self, key: &str) -> Result<String> {
        let r = self
            .0
            .get(key)
            .ok_or_else(|| format!("missing record {key}"))?;
        let pin = r.pending_subject_pin()?;
        Ok(format!(
            r#"{{"schema":1,"status":"ok","target_sha256_v1":"{pin}","authored_value":{},"authored_unit":{},"subject":{},"reviewer_identity_verified":false}}"#,
            quote(&r.raw),
            quote(&r.symbol),
            r.json()
        ))
    }

    /// A source edit may choose a different revision, not give an existing
    /// revision new data or evidence. Compare saved authored fields (including
    /// unconsumed device parameters), independent of row order and outer framing.
    pub(crate) fn check_shared_revisions(&self, proposed: &Self) -> Result<()> {
        for (key, old) in &self.0 {
            let Some(new) = proposed.0.get(key) else {
                continue;
            };
            // id and revision are already fixed by the key. Parsed parameter
            // values alone would lose original units, spelling and unused fields.
            if old.raw != new.raw
                || old.symbol != new.symbol
                || old.source != new.source
                || old.meta.conditions != new.meta.conditions
                || old.meta.review != new.meta.review
                || old.meta.audit != new.meta.audit
            {
                return Err(format!(
                    "C23_LOCKED_REVISION {key} differs from the original project; use a distinct record revision for new data; source edits do not review records"
                ));
            }
        }
        // Standalone snapshots can be independently authored. A normal edit
        // of this specific project cannot invent an audit for a new revision,
        // or silently change the field schema by dropping the older row first.
        let prior_by_id: BTreeMap<_, _> = self.0.values().map(|r| (r.id.as_str(), r)).collect();
        for (key, new) in &proposed.0 {
            if self.0.contains_key(key) {
                continue;
            }
            if let Some(old) = prior_by_id.get(new.id.as_str())
                && old.schema().ne(new.schema())
            {
                return Err(format!(
                    "C23_REVISION_SCHEMA fields or parameter quantity changed for {}",
                    new.id
                ));
            }
            if new.meta.review != "pending" {
                return Err(format!(
                    "C23_NEW_RECORD {key} must be pending in a source edit; package separately reviewed records from the database explicitly"
                ));
            }
        }
        Ok(())
    }
    fn validated_output(self, changed: usize) -> Result<(String, usize)> {
        let out = Self::encode_rows(self.0.values());
        // Check the final combined schema and output limits before creating any file.
        Self::parse(&out)?;
        Ok((out, changed))
    }

    pub fn import(mut self, batch: &str) -> Result<(String, usize)> {
        let incoming = Self::parse(batch)?;
        let count = incoming.0.len();
        for (key, record) in incoming.0 {
            if record.meta.review != "pending" {
                return Err(format!("{key}: import requires pending"));
            }
            if self.0.insert(key.clone(), record).is_some() {
                return Err(format!("duplicate {key}"));
            }
        }
        self.validated_output(count)
    }

    pub fn review(self, decisions: &str) -> Result<(String, usize)> {
        self.apply_decisions(decisions, false)
            .map(|(out, count, _)| (out, count))
    }

    /// Explicit portable-review mode. Never downgrade a decision without a
    /// pinned subject to the older local, four-column declaration.
    pub fn review_pinned(self, decisions: &str) -> Result<(String, String)> {
        let (data, count, rows) = self.apply_decisions(decisions, true)?;
        let matched = rows.join(",");
        let receipt = format!(
            r#"{{"schema":1,"status":"ok","changed":{count},"review_target":"matched-v1","reviewer_identity_verified":false,"targets":[{matched}]}}"#
        );
        Ok((data, receipt))
    }

    /// Reconstruct just the decision subjects as pending in a private copy of
    /// the selected database, then replay the unchanged strict reviewer. All
    /// unsupplied rows stay as they were; no database or authority is created.
    pub(crate) fn verify_carried_review(
        mut self,
        decisions: &str,
        receipt: &str,
    ) -> Result<(usize, usize)> {
        if decisions.len() > DATABASE_LIMIT {
            return Err("C25_REVIEW_LIMIT decisions too large".into());
        }
        let original = Self::encode_rows(self.0.values());
        let selected = self.0.len();
        let mut n = 0;
        for line in decisions.trim_start_matches('\u{feff}').lines().skip(1) {
            let (key, _) = line
                .split_once('\t')
                .ok_or("C25_REVIEW_ROW malformed decisions")?;
            let rec = self
                .0
                .get_mut(key)
                .ok_or_else(|| format!("C25_REVIEW_SCOPE {key} not selected in this project"))?;
            if rec.meta.review != "reviewed" || rec.meta.audit.is_none() {
                return Err(format!(
                    "C25_REVIEW_STATE {key} is not selected as an audited reviewed row or occurs twice"
                ));
            }
            rec.meta.review = "pending".to_owned();
            rec.meta.audit = None;
            n += 1;
        }
        let (replayed, canonical) = self.review_pinned(decisions)?;
        if original != replayed {
            return Err("C25_REVIEW_REPLAY replay does not reproduce the selected database and its original audit".into());
        }
        if canonical != receipt {
            return Err(
                "C25_REVIEW_RECEIPT supplied receipt differs from native strict replay".into(),
            );
        }
        Ok((n, selected))
    }

    fn apply_decisions(
        mut self,
        decisions: &str,
        require_pin: bool,
    ) -> Result<(String, usize, Vec<String>)> {
        if decisions.len() > DATABASE_LIMIT {
            return Err("review file too large".into());
        }
        let mut lines = decisions.trim_start_matches('\u{feff}').lines();
        let header = if require_pin {
            PINNED_DECISIONS
        } else {
            DECISIONS
        };
        if lines.next() != Some(header) {
            return Err(format!("expected {header}"));
        }
        let mut count = 0;
        let mut receipts = Vec::new();
        for (i, row) in lines.enumerate() {
            if row.len() > 1024 {
                return Err(format!("review row {} too long", i + 2));
            }
            let fields: Vec<_> = row.split('\t').collect();
            let (key, pin, decision, who, why) = match fields.as_slice() {
                [k, p, d, w, e] if require_pin => (*k, Some(*p), *d, *w, *e),
                [k, d, w, e] if !require_pin => (*k, None, *d, *w, *e),
                _ if require_pin => return Err(format!("review row {} needs five columns", i + 2)),
                _ => return Err(format!("review row {} needs four columns", i + 2)),
            };
            let record = self
                .0
                .get_mut(key)
                .ok_or_else(|| format!("missing record {key}"))?;
            if record.meta.review != "pending" {
                return Err(format!("{key} is not pending"));
            }
            if let Some(pin) = pin
                && (pin.len() != 64
                    || !pin
                        .bytes()
                        .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
                    || pin != record.pending_subject_pin()?)
            {
                return Err(format!(
                    "C24_REVIEW_TARGET {key} does not match the pinned pending record"
                ));
            }
            if !matches!(decision, "reviewed" | "rejected") || !valid_text(who) || !valid_text(why)
            {
                return Err(format!("{key}: invalid decision, reviewer or evidence"));
            }
            if let Some(pin) = pin {
                receipts.push(format!(r#"{{"record":{},"target_sha256_v1":{},"decision":{},"reviewer":{},"evidence":{}}}"#, quote(key),quote(pin),quote(decision),quote(who),quote(why)));
            }
            record.meta.review = decision.to_string();
            record.meta.audit = Some((who.to_string(), why.to_string()));
            count += 1;
        }
        if count == 0 {
            return Err("empty review".into());
        }
        let (out, count) = self.validated_output(count)?;
        Ok((out, count, receipts))
    }
}
