//! Exact versioned generalized-array static price; no admission or execution.
use super::*;
use crate::runtime_foundation::array_static::{self, ArrayTransform};
const ARRAY_FIELDS: usize = 64;
pub(super) const PRICE_BYTES_ARRAY: u64 = (DOMAIN.len() + 4 + 1 + 32 + ARRAY_FIELDS * 8) as u64;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MixedArrayPriceV1 {
    pub common: MixedPriceV1,
    // Reserved unified CSC capability fields: zero until a separately
    // qualified same-profile sparse admission/execution extension.
    pub canonical_admission_work: u64,
    pub csc_execution_guard_work: u64,
    pub native_apply_extra_work: u64,
    pub native_apply_calls_max: u64,
    pub native_apply_terms_max: u64,
    pub native_apply_output_bytes_max: u64,
    pub dense_ingress_extra_work: u64,
    pub array_layout_extra_work: u64,
    pub array_metadata_payload_extra: u64,
    pub metadata_transform_calls_max: u64,
    pub metadata_transform_work_max: u64,
    pub materialize_calls_max: u64,
    pub materialize_words_max: u64,
    pub materialize_copy_bytes_max: u64,
    pub materialize_work_max: u64,
}
impl MixedArrayPriceV1 {
    fn words_extra(&self) -> [u64; 15] {
        [
            self.canonical_admission_work,
            self.csc_execution_guard_work,
            self.native_apply_extra_work,
            self.native_apply_calls_max,
            self.native_apply_terms_max,
            self.native_apply_output_bytes_max,
            self.dense_ingress_extra_work,
            self.array_layout_extra_work,
            self.array_metadata_payload_extra,
            self.metadata_transform_calls_max,
            self.metadata_transform_work_max,
            self.materialize_calls_max,
            self.materialize_words_max,
            self.materialize_copy_bytes_max,
            self.materialize_work_max,
        ]
    }
}
pub(in super::super) fn compile_price_array(source_bytes: usize) -> M<MixedCompileQuoteV1> {
    let mut q = compile_price(source_bytes)?;
    q.work = plus(q.work, 128 * 497 * 512)?;
    q.payload_bytes = plus(q.payload_bytes, 512 * 256)?;
    need(
        q.work <= 128_000_000 && q.payload_bytes <= PAYLOAD,
        "C7_COMPILE_LIMIT",
    )?;
    Ok(q)
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Extras {
    pub(super) dense_ingress_extra_work: u64,
    pub(super) array_layout_extra_work: u64,
    pub(super) array_metadata_payload_extra: u64,
    metadata_transform_calls_max: u64,
    metadata_transform_work_max: u64,
    materialize_calls_max: u64,
    materialize_words_max: u64,
    materialize_copy_bytes_max: u64,
    materialize_work_max: u64,
}
fn add_weight(out: &mut u64, count: u64, w: u64) -> M<()> {
    *out = plus(*out, times(count, w)?)?;
    Ok(())
}
impl Extras {
    fn derive(p: &sealed::VerifiedMixedPlanV1) -> M<Self> {
        let core = p.core();
        let q = p.template();
        let g = &core.stat.graph;
        let root = g.block(Id { def: 0, step: 0 })?;
        let finish = g.block(core.stat.finish)?;
        let specs = core.catalog().array().ok_or(reject("C7_PRICE_IDENTITY"))?;
        let f = num(root.input.len())?;
        need(
            f == num(specs.len())?
                && f == q.fixed_roots
                && core.plans.values().all(|p| p.version == 9),
            "C7_PRICE_IDENTITY",
        )?;
        let mut e = Self::default();
        for s in specs {
            let guard = s.checked().map_err(host)?;
            let d = *root.input.get(&s.name).ok_or(reject("C7_PRICE_IDENTITY"))?;
            need(d == guard.d, "C7_PRICE_IDENTITY")?;
            let wanted = plus(s.cap / 8, 384)?;
            e.dense_ingress_extra_work = plus(
                e.dense_ingress_extra_work,
                minus(wanted, binding_cost(d).map_err(host)?)?,
            )?;
        }
        // Potential initial physical root capacity checks + one real count
        // scalar metadata read. Count is never rescanned by the loop head.
        e.dense_ingress_extra_work = plus(e.dense_ingress_extra_work, times(384, plus(f, 1)?)?)?;
        let mut guard_sites = 0u64;
        let mut max_reg = 0u64;
        for b in g.iter() {
            for edge in &b.edges {
                add_weight(
                    &mut guard_sites,
                    num(g.block(edge.to)?.input.len())?,
                    edge.weight,
                )?;
            }
            match &b.term {
                Term::Numeric(_) => {
                    let plan = plan_at(core, b.id)?;
                    max_reg = max_reg.max(num(plan.inst.len())?);
                    add_weight(
                        &mut guard_sites,
                        plus(num(b.output.len())?, num(plan.inst.len())?)?,
                        b.weight,
                    )?;
                    for ins in &plan.inst {
                        match &ins.op {
                            Op::GemmF64 { .. } => add_weight(&mut guard_sites, 2, b.weight)?,
                            Op::ArrayTransform { source, transform } => {
                                add_weight(&mut guard_sites, 2, b.weight)?;
                                let src = reg(&plan.inst, *source, ins.span)?.desc.shape;
                                let out = ins.desc.shape;
                                let work =
                                    array_static::transform_work(transform, src, out, ins.span)?;
                                if matches!(transform, ArrayTransform::Materialize) {
                                    add_weight(&mut e.materialize_calls_max, 1, b.weight)?;
                                    add_weight(
                                        &mut e.materialize_words_max,
                                        out.logical(),
                                        b.weight,
                                    )?;
                                    add_weight(&mut e.materialize_work_max, work, b.weight)?;
                                } else {
                                    add_weight(&mut e.metadata_transform_calls_max, 1, b.weight)?;
                                    add_weight(&mut e.metadata_transform_work_max, work, b.weight)?;
                                }
                            }
                            Op::Input(_) => {}
                            _ => return Err(reject("C7_PRICE_IDENTITY")),
                        }
                    }
                }
                Term::Call { .. } => {
                    add_weight(&mut guard_sites, plus(1, num(b.output.len())?)?, b.weight)?
                }
                Term::Lt { .. } => add_weight(&mut guard_sites, 2, b.weight)?,
                _ => {}
            }
        }
        e.materialize_copy_bytes_max = times(8, e.materialize_words_max)?;
        need(
            e.materialize_copy_bytes_max <= q.generated,
            "C7_PRICE_IDENTITY",
        )?;
        guard_sites = sum([guard_sites, num(finish.input.len())?, q.census.sum_m])?;
        let refs = plus(times(f, q.census.cuts)?, q.census.sum_m)?;
        e.array_layout_extra_work = plus(times(384, guard_sites)?, times(256, refs)?)?;
        e.array_metadata_payload_extra = plus(
            times(256, sum([q.max_h, num(finish.input.len())?, max_reg])?)?,
            1024,
        )?;
        Ok(e)
    }
}
/// Exact existing numeric hash protocol message feed. Names and shape records
/// retain the old encoders; only the rank-dependent message sizes and the
/// newly typed transform's shared encoder determine new numbers.
pub(super) fn numeric_hash_stats(p: &Plan) -> M<(u64, u64)> {
    array_static::shallow_plan(p, Policy::default())?;
    let (mut bytes, mut blocks) = (178u64, 5u64);
    fn charge(bytes: &mut u64, blocks: &mut u64, len: u64) -> M<()> {
        *bytes = plus(*bytes, len)?;
        *blocks = plus(*blocks, sha_blocks(len)?)?;
        Ok(())
    }
    fn linked(bytes: &mut u64, blocks: &mut u64, len: u64) -> M<()> {
        charge(bytes, blocks, len)?;
        charge(bytes, blocks, 73)
    }
    for (n, d) in &p.inputs {
        // SealRecord::name's message has separately hashed original bytes
        // and exactly 8-byte length +32-byte hash, no second name hash here.
        charge(&mut bytes, &mut blocks, num(n.len())?)?;
        let mut r = SealRecord::new();
        r.desc(*d);
        linked(&mut bytes, &mut blocks, plus(40, num(r.bytes().len())?)?)?;
    }
    for i in &p.inst {
        let mut r = SealRecord::new();
        r.desc(i.desc);
        r.uint(i.span.start as u64);
        r.uint(i.span.end as u64);
        let len = match &i.op {
            Op::Input(_) => plus(num(r.bytes().len())?, 9)?,
            Op::GemmF64 { .. } => plus(num(r.bytes().len())?, 18)?,
            Op::ArrayTransform { source, transform } => {
                array_static::seal_transform(&mut r, *source, transform);
                num(r.bytes().len())?
            }
            _ => return Err(reject("C7_PRICE_IDENTITY")),
        };
        linked(&mut bytes, &mut blocks, len)?;
    }
    for (n, _) in &p.binds {
        charge(&mut bytes, &mut blocks, num(n.len())?)?;
        linked(&mut bytes, &mut blocks, 48)?;
    }
    Ok((bytes, blocks))
}
fn price_digest(structural: [u8; 32], price: &MixedArrayPriceV1) -> M<[u8; 32]> {
    need(
        price.common.price_hash_bytes == PRICE_BYTES_ARRAY,
        "C7_PRICE_IDENTITY",
    )?;
    let mut h = crate::content_digest::StreamSha::new();
    for raw in [DOMAIN, &1u32.to_le_bytes(), &[3u8], &structural] {
        h.update(raw).ok_or(reject("C7_PRICE_IDENTITY"))?;
    }
    for v in price.common.words().into_iter().chain(price.words_extra()) {
        h.update(&v.to_le_bytes())
            .ok_or(reject("C7_PRICE_IDENTITY"))?;
    }
    Ok(h.finish())
}
pub(in super::super) struct ArrayProductionPlan {
    pub(in super::super) structural: sealed::VerifiedMixedPlanV1,
    pub(in super::super) price: MixedArrayPriceV1,
    pub(in super::super) price_id: [u8; 32],
    witness: Option<[u8; 32]>,
}
impl ArrayProductionPlan {
    pub(in super::super) fn new(
        structural: sealed::VerifiedMixedPlanV1,
        compile: MixedCompileQuoteV1,
    ) -> M<Self> {
        let e = Extras::derive(&structural)?;
        let common = actual_price_common(&structural, compile, None, Some(&e))?;
        let price = MixedArrayPriceV1 {
            common,
            canonical_admission_work: 0,
            csc_execution_guard_work: 0,
            native_apply_extra_work: 0,
            native_apply_calls_max: 0,
            native_apply_terms_max: 0,
            native_apply_output_bytes_max: 0,
            dense_ingress_extra_work: e.dense_ingress_extra_work,
            array_layout_extra_work: e.array_layout_extra_work,
            array_metadata_payload_extra: e.array_metadata_payload_extra,
            metadata_transform_calls_max: e.metadata_transform_calls_max,
            metadata_transform_work_max: e.metadata_transform_work_max,
            materialize_calls_max: e.materialize_calls_max,
            materialize_words_max: e.materialize_words_max,
            materialize_copy_bytes_max: e.materialize_copy_bytes_max,
            materialize_work_max: e.materialize_work_max,
        };
        let price_id = price_digest(structural.seal_id(), &price)?;
        let mut p = Self {
            structural,
            price,
            price_id,
            witness: None,
        };
        issue_control_witness(&mut p.witness, price_id);
        verify_control_witness(p.witness, p.price_id)?;
        Ok(p)
    }
    pub(in super::super) fn verify_price(&self) -> M<()> {
        need(
            price_digest(self.structural.seal_id(), &self.price)? == self.price_id,
            "C7_PRICE_IDENTITY",
        )?;
        verify_control_witness(self.witness, self.price_id)
    }
}

impl ArrayProductionPlan {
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
impl sealed::AdmissionPolicy for ArrayProductionPlan {
    type Quote = MixedJobQuoteV1;
    fn profile(&self) -> u8 {
        3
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
        ArrayProductionPlan::verify_price(self)
    }
}
