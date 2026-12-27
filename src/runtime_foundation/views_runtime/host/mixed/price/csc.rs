//! Versioned price for the separate bounded CSC mixed-host profile.
use super::*;

const CSC_FIELDS: usize = PRICE_FIELDS + 6;
pub(super) const PRICE_BYTES_CSC: u64 = (DOMAIN.len() + 4 + 1 + 32 + CSC_FIELDS * 8) as u64;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MixedCscPriceV1 {
    pub common: MixedPriceV1,
    pub canonical_admission_work: u64,
    pub csc_execution_guard_work: u64,
    pub native_apply_extra_work: u64,
    pub native_apply_calls_max: u64,
    pub native_apply_terms_max: u64,
    pub native_apply_output_bytes_max: u64,
}
impl MixedCscPriceV1 {
    fn words_extra(&self) -> [u64; 6] {
        [
            self.canonical_admission_work,
            self.csc_execution_guard_work,
            self.native_apply_extra_work,
            self.native_apply_calls_max,
            self.native_apply_terms_max,
            self.native_apply_output_bytes_max,
        ]
    }
}
pub(super) struct Extras {
    pub(super) canonical_admission_work: u64,
    pub(super) csc_execution_guard_work: u64,
    pub(super) native_apply_extra_work: u64,
    native_apply_calls_max: u64,
    native_apply_terms_max: u64,
    native_apply_output_bytes_max: u64,
    pub(super) table_work: u64,
    pub(super) metadata_payload: u64,
}
fn csc_slots(sig: &Sig) -> M<u64> {
    num(sig.values().filter(|d| d.kind == Kind::CscF64).count())
}
fn v_scan(c: u64, u: u64) -> M<u64> {
    sum([32, times(8, plus(c, 1)?)?, times(16, u)?])
}
fn k_apply(m: u64, c: u64, u: u64) -> M<u64> {
    sum([16, times(4, c)?, times(8, u)?, times(4, m)?])
}
fn add_weight(total: &mut u64, count: u64, weight: u64) -> M<()> {
    *total = plus(*total, times(count, weight)?)?;
    Ok(())
}
impl Extras {
    fn derive(core: &MixedPlan) -> M<Self> {
        need(
            core.catalog().profile() == 2 && core.plans.values().all(|p| p.version == 8),
            "C7_PRICE_IDENTITY",
        )?;
        let g = &core.stat.graph;
        let root = g.block(Id { def: 0, step: 0 })?;
        let finish = g.block(core.stat.finish)?;
        let f = num(root.input.len())?;
        let s = csc_slots(&root.input)?;
        let declared = core.catalog().csc().ok_or(reject("C7_PRICE_IDENTITY"))?;
        need(num(declared.len())? == f, "C7_PRICE_IDENTITY")?;
        let canonical_admission_work = root
            .input
            .values()
            .filter(|d| d.kind == Kind::CscF64)
            .try_fold(0, |a, d| plus(a, v_scan(d.dims().1, d.nnz)?))?;
        let table_work = sum([32, times(4, f)?, times(4, s)?])?;
        let metadata_payload = plus(1024, times(32, s)?)?;
        let mut calls = g.iter().filter(|b| matches!(b.term, Term::Call { .. }));
        let call = calls.next().ok_or(reject("C7_PRICE_IDENTITY"))?;
        need(calls.next().is_none(), "C7_PRICE_IDENTITY")?;
        let parent = csc_slots(&call.input)?;
        let mut guard_sites = 0;
        let mut native_apply_extra_work = 0;
        let mut native_apply_calls_max = 0;
        let mut native_apply_terms_max = 0;
        let mut native_apply_output_bytes_max = 0;
        for b in g.iter() {
            // Normal edges, enter and continue each have one destination guard.
            for e in &b.edges {
                add_weight(
                    &mut guard_sites,
                    csc_slots(&g.block(e.to)?.input)?,
                    e.weight,
                )?;
            }
            match &b.term {
                Term::Numeric(_) => {
                    let p = plan_at(core, b.id)?;
                    let j = num(p
                        .inst
                        .iter()
                        .filter(|r| r.desc.kind == Kind::CscF64)
                        .count())?;
                    // All admitted CSC register introductions are immutable inputs.
                    need(
                        p.inst
                            .iter()
                            .all(|r| r.desc.kind != Kind::CscF64 || matches!(r.op, Op::Input(_))),
                        "C7_PRICE_IDENTITY",
                    )?;
                    let mut applies = 0;
                    for ins in &p.inst {
                        if let Op::NativeSpmv(a, _) = ins.op {
                            let d = p.inst.get(a).ok_or(reject("C7_PRICE_IDENTITY"))?.desc;
                            need(
                                d.kind == Kind::CscF64 && d.shape.axes().len() == 2,
                                "C7_PRICE_IDENTITY",
                            )?;
                            let (m, c) = d.dims();
                            need(
                                ins.desc.kind == Kind::DenseF64 && ins.desc.shape.axes() == [m, 1],
                                "C7_PRICE_IDENTITY",
                            )?;
                            applies = plus(applies, 1)?;
                            add_weight(&mut native_apply_calls_max, 1, b.weight)?;
                            add_weight(&mut native_apply_terms_max, d.nnz, b.weight)?;
                            add_weight(&mut native_apply_output_bytes_max, times(8, m)?, b.weight)?;
                            add_weight(
                                &mut native_apply_extra_work,
                                k_apply(m, c, d.nnz)?,
                                b.weight,
                            )?;
                        }
                    }
                    // Region boundary, CSC input register and native-use guard.
                    add_weight(
                        &mut guard_sites,
                        sum([csc_slots(&b.output)?, j, applies])?,
                        b.weight,
                    )?;
                    let ancestor = if b.id.def == 0 { 0 } else { parent };
                    // Exact before-bind and after-bind potential live CSC refs.
                    add_weight(
                        &mut guard_sites,
                        sum([s, ancestor, csc_slots(&b.input)?, j])?,
                        b.weight,
                    )?;
                    add_weight(
                        &mut guard_sites,
                        sum([s, ancestor, csc_slots(&b.output)?])?,
                        b.weight,
                    )?;
                }
                Term::Call {
                    ret, child_return, ..
                } => {
                    let child = g.block(Id { def: 1, step: 0 })?;
                    let returned = g
                        .block(*child_return)?
                        .output
                        .get(ret)
                        .ok_or(reject("C7_PRICE_IDENTITY"))?;
                    // Additional individual returned value + parent return guard;
                    // enter/continue already charged through stored edge destinations.
                    add_weight(
                        &mut guard_sites,
                        plus(
                            csc_slots(&b.output)?,
                            u64::from(returned.kind == Kind::CscF64),
                        )?,
                        b.weight,
                    )?;
                    // Two actual liveness census sites: child entry, child popped.
                    add_weight(
                        &mut guard_sites,
                        sum([s, csc_slots(&b.input)?, csc_slots(&child.input)?])?,
                        b.weight,
                    )?;
                    add_weight(&mut guard_sites, plus(s, csc_slots(&b.output)?)?, b.weight)?;
                }
                _ => {}
            }
        }
        // Final staged commit guard and final live census.
        guard_sites = sum([
            guard_sites,
            csc_slots(&finish.input)?,
            s,
            csc_slots(&finish.input)?,
        ])?;
        let csc_execution_guard_work = times(plus(32, times(4, s)?)?, guard_sites)?;
        Ok(Self {
            canonical_admission_work,
            csc_execution_guard_work,
            native_apply_extra_work,
            native_apply_calls_max,
            native_apply_terms_max,
            native_apply_output_bytes_max,
            table_work,
            metadata_payload,
        })
    }
}
fn digest_csc(structure: [u8; 32], price: &MixedCscPriceV1) -> M<[u8; 32]> {
    need(
        price.common.price_hash_bytes == PRICE_BYTES_CSC,
        "C7_PRICE_IDENTITY",
    )?;
    let mut h = crate::content_digest::StreamSha::new();
    for raw in [DOMAIN, &1u32.to_le_bytes(), &[2], &structure] {
        h.update(raw).ok_or(reject("C7_PRICE_IDENTITY"))?;
    }
    for v in price.common.words().into_iter().chain(price.words_extra()) {
        h.update(&v.to_le_bytes())
            .ok_or(reject("C7_PRICE_IDENTITY"))?;
    }
    Ok(h.finish())
}
pub(in super::super) struct CscProductionPlan {
    pub(in super::super) structural: sealed::VerifiedMixedPlanV1,
    pub(in super::super) price: MixedCscPriceV1,
    pub(in super::super) price_id: [u8; 32],
    witness: Option<[u8; 32]>,
}
impl CscProductionPlan {
    #[rustfmt::skip]    pub(in super::super) fn new(
        structural: sealed::VerifiedMixedPlanV1,
        compile: MixedCompileQuoteV1,
    ) -> M<Self> {
        let extra = Extras::derive(structural.core())?;
        let common = actual_price_common( &structural, compile, Some(&extra), #[cfg(feature = "runtime-mixed-array-experimental")] None, )?;
        let price = MixedCscPriceV1 {
            common,
            canonical_admission_work: extra.canonical_admission_work,
            csc_execution_guard_work: extra.csc_execution_guard_work,
            native_apply_extra_work: extra.native_apply_extra_work,
            native_apply_calls_max: extra.native_apply_calls_max,
            native_apply_terms_max: extra.native_apply_terms_max,
            native_apply_output_bytes_max: extra.native_apply_output_bytes_max,
        };
        need(
            price.native_apply_output_bytes_max <= price.common.generated_bytes,
            "C7_PRICE_IDENTITY",
        )?;
        let price_id = digest_csc(structural.seal_id(), &price)?;
        let mut result = Self {
            structural,
            price,
            price_id,
            witness: None,
        };
        issue_control_witness(&mut result.witness, price_id);
        verify_control_witness(result.witness, result.price_id)?;
        Ok(result)
    }
}

impl CscProductionPlan {
    pub(in super::super) fn admit<'a>(
        &'a self,
        values: &[(String, Handle)],
        limits: JobLimits,
        control_limits: ControlLimits,
        probe: &mut impl FnMut(StaticPhase) -> bool,
    ) -> M<(Admission<'a>, MixedJobQuoteV1)> {
        sealed::admit_with_policy(
            &self.structural,
            values,
            limits,
            control_limits,
            probe,
            self,
        )
    }
}
impl sealed::AdmissionPolicy for CscProductionPlan {
    type Quote = MixedJobQuoteV1;
    fn profile(&self) -> u8 {
        2
    }
    fn before_bind(&self, limits: JobLimits) -> M<()> {
        need(
            limits.work >= self.price.common.admission_work,
            "C7_ADMISSION_WORK_LIMIT",
        )
    }
    fn check(
        &self,
        old: &MixedQuote,
        limits: JobLimits,
        control_limits: ControlLimits,
    ) -> M<Self::Quote> {
        check_common_price(&self.price.common, old, limits, control_limits)
    }
    fn verify_price(&self) -> M<()> {
        need(
            digest_csc(self.structural.seal_id(), &self.price)? == self.price_id,
            "C7_PRICE_IDENTITY",
        )?;
        verify_control_witness(self.witness, self.price_id)
    }
}
