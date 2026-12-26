//! Explicit source-backed projection of a native locked equation trace.
//! Ordinary numeric arrays are unchanged and do not carry units or provenance.
use super::EngineeringProject;
use crate::{
    Matrix, Result, Workspace,
    content_digest::{addressed, addressed_bytes},
    limits::MATRIX_ELEMENTS,
    report::quote,
};
use std::fmt::Write;

pub const SOURCE_LIMIT: usize = crate::PROJECT_LIMIT;
pub const RECEIPT_LIMIT: usize = 4 * 1024 * 1024;
const CONTRACT: &str = "ruat-locked-trace-projection/1; native-ruat2-rk4-c32; all ordered time/channel f64 bits big-endian; workspace=time_s,value column vectors; no script";
pub struct Projection {
    workspace: String,
    receipt: String,
    result_id: String,
    exit: u8,
}
fn vector_id(v: &[f64]) -> String {
    // Hash one bounded vector at a time, never materialize the entire human
    // decimal waveform just to identify it.
    let mut bytes = Vec::with_capacity(v.len() * 8);
    for x in v {
        bytes.extend_from_slice(&x.to_bits().to_be_bytes());
    }
    addressed_bytes("c33-binary64-vector", &bytes)
}
pub fn valid_pin(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
impl Projection {
    pub fn values_only(&self) -> &str {
        &self.workspace
    }
    pub fn receipt(&self) -> &str {
        &self.receipt
    }
    pub fn into_receipt(self) -> String {
        self.receipt
    }
    pub fn result_id(&self) -> &str {
        &self.result_id
    }
    pub fn exit(&self) -> u8 {
        self.exit
    }
    pub fn from_archive(source: &str, field: &str, unit: &str) -> Result<Self> {
        if source.len() > SOURCE_LIMIT
            || !crate::identifier(field)
            || unit.is_empty()
            || unit.len() > 96
        {
            return Err("C33_INPUT expected an at-most-8-MiB workbench envelope, exact field and declared unit".into());
        }
        let p = EngineeringProject::open(source)?;
        let lock = p.locked_equation().ok_or(
            "C33_MODEL expected a native version-locked ruat 2 equation in a workbench envelope",
        )?;
        let (count, declared, quantity) = lock
            .trace_definition(field)
            .ok_or("C33_FIELD unknown authored output trace")?;
        if declared != unit {
            return Err("C33_UNIT expected exact declared unit (no implied conversion)".into());
        }
        if count > MATRIX_ELEMENTS {
            return Err("C33_LIMIT selected time and values must each fit one native matrix (100000 samples)".into());
        }
        let run = p.run()?;
        let exit = run.exit();
        if exit == 2 {
            return Err(format!(
                "C33_REFERENCE invalid original evidence: {}",
                run.independent
                    .message
                    .as_deref()
                    .unwrap_or("invalid comparison")
            ));
        }
        let source_id = addressed("source-project", source);
        let time = run.waves.time();
        let mut all = format!("time_s\t{}\t{}\n", time.len(), vector_id(time));
        for ch in run.waves.channels() {
            let _ = writeln!(all, "{}\t{}\t{}", ch.name, ch.unit, vector_id(&ch.values));
        }
        let waves_id = addressed("c33-complete-wave-manifest", &all);
        let engine_id = addressed("c33-engine", &run.engine_result);
        let comparisons = run.independent.json();
        let comparison_id = addressed("c33-reference", &comparisons);
        let run_id = addressed(
            "c33-run",
            &format!("{CONTRACT}\n{source_id}\n{waves_id}\n{engine_id}\n{comparison_id}\n{exit}\n"),
        );
        let chosen = run.waves.signal(field)?;
        let mut ws = Workspace::default();
        ws.insert("time_s", Matrix::new(count, 1, time.to_vec())?)?;
        ws.insert("value", Matrix::new(count, 1, chosen.values().to_vec())?)?;
        let workspace = ws.encode();
        if workspace.len() > Workspace::FILE_LIMIT {
            return Err("C33_LIMIT derived workspace exceeds native snapshot byte limit".into());
        }
        let ws_id = addressed("workspace", &workspace);
        let (si, labels, temperature) = quantity.trace_signature();
        let result_id = addressed(
            "c33-projection",
            &format!("{run_id}\n{field}\n{declared}\n{si:?}\n{labels:?}\n{temperature}\n{ws_id}\n"),
        );
        let format = source.split_once('\n').ok_or("C33_INPUT missing header")?.0;
        let carried = match p.review_coverage {
            Some((n, total)) => format!(
                r#"{{"covered":{n},"selected":{total},"external_receipt":"not-held-here","reviewer_identity_verified":false}}"#
            ),
            None => "null".into(),
        };
        let ws_scope = "detached numeric columns only: time_s and value. Neither array carries units, origin, reference verdict or reviewer identity by itself.";
        let mut receipt = format!(
            concat!(
                r#"{{"schema":"ruat-locked-trace-projection/1","contract":{},"source_format":{},"source_id":"{}","run_id":"{}","result_id":"{}","full_wave_id":"{}","workspace_id":"{}","#,
                r#""selection":{{"field":{},"declared_unit":{},"direction":"authored trace output","si_kg_m_s_A_K_mol_cd":{:?},"angle_cycle_exponents":{:?},"temperature":{}}},"samples":{},"time_unit":"s","#,
                r#""numeric_workspace_scope":{},"run_exit":{},"point_checks":{},"reference":{},"engine":{},"carried_review":{},"parameter_scope":"all original model bindings, not asserted single-channel dependencies","source_identity_verified":false}}"#
            ),
            quote(CONTRACT),
            quote(format),
            source_id,
            run_id,
            result_id,
            waves_id,
            ws_id,
            quote(field),
            quote(declared),
            si,
            labels,
            quote(temperature),
            count,
            quote(ws_scope),
            exit,
            quote(run.point_checks),
            comparisons,
            run.engine_result,
            carried
        );
        receipt.push('\n');
        if receipt.len() > RECEIPT_LIMIT {
            return Err("C33_LIMIT receipt exceeds bounded projection limit".into());
        }
        Ok(Self {
            workspace,
            receipt,
            result_id,
            exit,
        })
    }
    pub fn check(&self, pin: &str, receipt: &str, workspace: &str) -> Result<()> {
        if !valid_pin(pin) || pin != self.result_id {
            return Err(
                "C33_PIN replay differs from independently held projection result ID".into(),
            );
        }
        if receipt != self.receipt {
            return Err("C33_RECEIPT declared field, unit, status, origin or receipt bytes differ from replay".into());
        }
        if workspace != self.workspace {
            return Err(
                "C33_WORKSPACE detached numeric snapshot differs from source replay".into(),
            );
        }
        Ok(())
    }
}
