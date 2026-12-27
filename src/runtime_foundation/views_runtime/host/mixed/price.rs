//! Public mixed host v1 logical production price, independent of historical evidence W/P.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MixedCompileQuoteV1 {
    pub source_bytes: u64,
    pub work: u64,
    pub payload_bytes: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MixedJobQuoteV1 {
    pub ingress_bytes: u64,
    pub backing_bytes: u64,
    pub admission_work: u64,
    pub execution_work: u64,
    pub total_work: u64,
    pub payload_bytes: u64,
    pub response_bytes: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MixedPriceV1 {
    pub compile_work: u64,
    pub compile_payload: u64,
    pub source_bytes: u64,
    pub source_fragments: u64,
    pub sites: u64,
    pub input_records: u64,
    pub instructions: u64,
    pub bindings: u64,
    pub weighted_bindings: u64,
    pub blocks: u64,
    pub edges: u64,
    pub maps: u64,
    pub closure_limit: u64,
    pub closure_passes: u64,
    pub declared_roots: u64,
    pub final_slots: u64,
    pub max_region_instructions: u64,
    pub max_ingress_bytes: u64,
    pub generated_bytes: u64,
    pub legacy_payload_without_ingress: u64,
    pub edge_payload: u64,
    pub execution_metadata_payload: u64,
    pub response_metadata: u64,
    pub root_binding_work: u64,
    pub initial_ledger_work: u64,
    pub initial_reference_work: u64,
    pub execution_base_work: u64,
    pub execution_layout_work: u64,
    pub execution_dispatch_work: u64,
    pub execution_probe_work: u64,
    pub execution_transition_work: u64,
    pub execution_instruction_work: u64,
    pub execution_binding_work: u64,
    pub execution_edge_work: u64,
    pub execution_result_work: u64,
    pub source_hash_blocks: u64,
    pub numeric_hash_blocks: u64,
    pub structural_hash_blocks: u64,
    pub price_hash_blocks: u64,
    pub source_hash_bytes: u64,
    pub numeric_hash_bytes: u64,
    pub structural_hash_bytes: u64,
    pub price_hash_bytes: u64,
    pub hash_work: u64,
    pub admission_metadata_work: u64,
    pub admission_work: u64,
    pub execution_work: u64,
    pub total_work: u64,
    pub payload_without_ingress: u64,
}
const PRICE_FIELDS: usize = 49;
const DOMAIN: &[u8] = b"NUMVERIS-MIXED-PRICE\0";
const PRICE_BYTES: u64 = (DOMAIN.len() + 4 + 1 + 32 + 8 * PRICE_FIELDS) as u64;
fn sum<const N: usize>(v: [u64; N]) -> M<u64> {
    v.into_iter().try_fold(0, plus)
}
fn minus(a: u64, b: u64) -> M<u64> {
    a.checked_sub(b).ok_or(reject("R_RESOURCE_OVERFLOW"))
}
fn sha_blocks(n: u64) -> M<u64> {
    sum([n / 64, 1, u64::from(n % 64 >= 56)])
}
pub(super) fn compile_price(source_bytes: usize) -> M<MixedCompileQuoteV1> {
    let s = num(source_bytes)?;
    need(s <= 4096, "C7_COMPILE_LIMIT")?;
    let work = sum([
        times(2304, s)?,
        128 * (16 + 128 + 32 + 16 + 24 + 512),
        128 * 497 * (128 + 32 + 512 + 16),
        8 * 262144,
        2_000_000,
    ])?;
    let payload_bytes = sum([
        times(128, s)?,
        512 * (16 + 128 + 32 + 16 + 24 + 512),
        2 * 262144,
        131072,
    ])?;
    need(
        work <= 128_000_000 && payload_bytes <= PAYLOAD,
        "C7_COMPILE_LIMIT",
    )?;
    Ok(MixedCompileQuoteV1 {
        source_bytes: s,
        work,
        payload_bytes,
    })
}
impl MixedPriceV1 {
    fn words(&self) -> [u64; PRICE_FIELDS] {
        [
            self.compile_work,
            self.compile_payload,
            self.source_bytes,
            self.source_fragments,
            self.sites,
            self.input_records,
            self.instructions,
            self.bindings,
            self.weighted_bindings,
            self.blocks,
            self.edges,
            self.maps,
            self.closure_limit,
            self.closure_passes,
            self.declared_roots,
            self.final_slots,
            self.max_region_instructions,
            self.max_ingress_bytes,
            self.generated_bytes,
            self.legacy_payload_without_ingress,
            self.edge_payload,
            self.execution_metadata_payload,
            self.response_metadata,
            self.root_binding_work,
            self.initial_ledger_work,
            self.initial_reference_work,
            self.execution_base_work,
            self.execution_layout_work,
            self.execution_dispatch_work,
            self.execution_probe_work,
            self.execution_transition_work,
            self.execution_instruction_work,
            self.execution_binding_work,
            self.execution_edge_work,
            self.execution_result_work,
            self.source_hash_blocks,
            self.numeric_hash_blocks,
            self.structural_hash_blocks,
            self.price_hash_blocks,
            self.source_hash_bytes,
            self.numeric_hash_bytes,
            self.structural_hash_bytes,
            self.price_hash_bytes,
            self.hash_work,
            self.admission_metadata_work,
            self.admission_work,
            self.execution_work,
            self.total_work,
            self.payload_without_ingress,
        ]
    }
    pub(super) fn quote(&self, ingress_bytes: u64) -> M<MixedJobQuoteV1> {
        need(ingress_bytes <= self.max_ingress_bytes, "C7_BACKING_LIMIT")?;
        Ok(MixedJobQuoteV1 {
            ingress_bytes,
            backing_bytes: plus(ingress_bytes, self.generated_bytes)?,
            admission_work: self.admission_work,
            execution_work: self.execution_work,
            total_work: self.total_work,
            payload_bytes: plus(ingress_bytes, self.payload_without_ingress)?,
            response_bytes: self.response_metadata,
        })
    }
}
fn price_digest(structural: [u8; 32], price: &MixedPriceV1) -> M<[u8; 32]> {
    let mut h = crate::content_digest::StreamSha::new();
    for raw in [DOMAIN, &1u32.to_le_bytes(), &[1u8], &structural] {
        h.update(raw).ok_or(reject("C7_PRICE_IDENTITY"))?;
    }
    for v in price.words() {
        h.update(&v.to_le_bytes())
            .ok_or(reject("C7_PRICE_IDENTITY"))?;
    }
    Ok(h.finish())
}
#[rustfmt::skip] fn actual_price(p: &sealed::VerifiedMixedPlanV1, compile: MixedCompileQuoteV1) -> M<MixedPriceV1> {
    actual_price_common(
        p,
        compile,
        #[cfg(feature = "runtime-mixed-csc-experimental")]
        None, #[cfg(feature="runtime-mixed-array-experimental")] None,
    )
}
#[rustfmt::skip] fn actual_price_common(
    p: &sealed::VerifiedMixedPlanV1,
    compile: MixedCompileQuoteV1,
    #[cfg(feature = "runtime-mixed-csc-experimental")] extra: Option<&csc::Extras>, #[cfg(feature="runtime-mixed-array-experimental")] array:Option<&array::Extras>,
) -> M<MixedPriceV1> {
    let core = p.core(); #[cfg(feature="runtime-mixed-array-experimental")] need((core.catalog().profile()==3)==array.is_some(),"C7_PRICE_IDENTITY")?;
    #[cfg(feature = "runtime-mixed-csc-experimental")]
    need(
        (core.catalog().profile() == 2) == extra.is_some(),
        "C7_PRICE_IDENTITY",
    )?;
    let q = p.template();
    need(
        compile == { #[cfg(feature="runtime-mixed-array-experimental")] {if array.is_some(){array::compile_price_array(core.source.len())?}else{compile_price(core.source.len())?}} #[cfg(not(feature="runtime-mixed-array-experimental"))] {compile_price(core.source.len())?} } && q.ingress == 0,
        "C7_PRICE_IDENTITY",
    )?;
    let root = core.stat.graph.block(Id { def: 0, step: 0 })?;
    let final_block = core.stat.graph.block(core.stat.finish)?;
    let mut input_records = 0;
    let mut numeric_hash_bytes = 0; #[cfg(feature="runtime-mixed-array-experimental")] let mut array_numeric_blocks=0;
    let mut max_region_instructions = 0;
    for plan in core.plans.values() {
        input_records = plus(input_records, num(plan.inputs.len())?)?;
        max_region_instructions = max_region_instructions.max(num(plan.inst.len())?); #[cfg(feature="runtime-mixed-array-experimental")] if array.is_some(){let(b,k)=array::numeric_hash_stats(plan)?;numeric_hash_bytes=plus(numeric_hash_bytes,b)?;array_numeric_blocks=plus(array_numeric_blocks,k)?;continue;}
        numeric_hash_bytes = plus(numeric_hash_bytes, 178)?;
        for (name, _) in &plan.inputs {
            numeric_hash_bytes = plus(numeric_hash_bytes, plus(147, num(name.len())?)?)?;
        }
        for (name, _) in &plan.binds {
            numeric_hash_bytes = plus(numeric_hash_bytes, plus(121, num(name.len())?)?)?;
        }
        for i in &plan.inst {
            let bytes = match i.op {
                Op::Input(_) => 132,
                Op::GemmF64 { .. } => 141,
                Op::Column(..) => 140,
                Op::CowSet(..) => 156,
                #[cfg(feature = "runtime-mixed-csc-experimental")]
                Op::NativeSpmv(..) if extra.is_some() && plan.version == 8 => 140,
                _ => return Err(reject("C7_PRICE_IDENTITY")),
            };
            numeric_hash_bytes = plus(numeric_hash_bytes, bytes)?;
        }
    }
    let mut weighted_bindings = 0;
    for block in core.stat.graph.iter() {
        if matches!(block.term, Term::Numeric(_)) {
            weighted_bindings = plus(
                weighted_bindings,
                times(block.weight, num(plan_at(core, block.id)?.binds.len())?)?,
            )?;
        }
    }
    let max_ingress_bytes = match core.catalog() {
        CatalogRef::Legacy(v) => v.iter().try_fold(0u64, |a, s| {
            let InputKind::Dense {
                max_backing_bytes, ..
            } = s.kind
            else {
                return Err(reject("C7_PRICE_IDENTITY"));
            };
            plus(a, max_backing_bytes)
        })?,
        #[cfg(feature = "runtime-mixed-csc-experimental")]
        CatalogRef::Csc(v) => v.iter().try_fold(0u64, |a, s| plus(a, s.cap()))?, #[cfg(feature = "runtime-mixed-array-experimental")] CatalogRef::Array(v) => v.iter().try_fold(0u64, |a, s| plus(a, s.cap))?,
    };
    let f = q.fixed_roots;
    let final_slots = num(final_block.input.len())?;
    let root_binding_work = hsum(&root.input)?;
    let initial_ledger_work = ledger_units(0, f)?;
    let initial_reference_work = times(4, f)?;
    let execution_base_work = sum([
        minus(q.legacy_w, root_binding_work)?,
        minus(q.control_w, 4)?,
        q.edge_w,
        q.edge_boundary_w,
        q.final_boundary_w,
        minus(q.census.work, initial_ledger_work)?,
        minus(q.reference_w, initial_reference_work)?,
    ])?;
    let execution_layout_work = times(128, plus(times(f, q.census.cuts)?, q.census.sum_m)?)?;
    let execution_dispatch_work = times(64, q.dynamic.visits)?;
    let execution_probe_work = times(32, minus(q.dynamic.probes, 3)?)?;
    let execution_transition_work = times(32, q.dynamic.transitions)?;
    let execution_instruction_work = times(64, q.dynamic.instructions)?;
    let execution_binding_work = times(64, weighted_bindings)?;
    let execution_edge_work = times(64, q.edge_pairs)?;
    let execution_result_work = times(64, final_slots)?;
    let execution_work = sum([
        execution_base_work,
        execution_layout_work,
        execution_dispatch_work,
        execution_probe_work,
        execution_transition_work,
        execution_instruction_work,
        execution_binding_work,
        execution_edge_work,
        execution_result_work,
    ])?;
    #[cfg(feature = "runtime-mixed-csc-experimental")]
    let execution_work = if let Some(e) = extra {
        sum([
            execution_work,
            e.csc_execution_guard_work,
            e.native_apply_extra_work,
        ])?
    } else {
        execution_work
    };
    #[cfg(feature="runtime-mixed-array-experimental")] let execution_work=if let Some(e)=array{plus(execution_work,e.array_layout_extra_work)?}else{execution_work}; let execution_metadata_payload = sum([
        times(128, q.max_h)?,
        times(16, max_region_instructions)?,
        times(256, final_slots)?,
        times(192, f)?,
        1024,
    ])?;
    #[cfg(feature = "runtime-mixed-csc-experimental")]
    let execution_metadata_payload = if let Some(e) = extra {
        plus(execution_metadata_payload, e.metadata_payload)?
    } else {
        execution_metadata_payload
    };
    #[cfg(feature="runtime-mixed-array-experimental")] let execution_metadata_payload=if let Some(e)=array{plus(execution_metadata_payload,e.array_metadata_payload_extra)?}else{execution_metadata_payload}; let payload_without_ingress = sum([q.legacy_p, q.edge_p, execution_metadata_payload])?;
    let source_hash_bytes = num(core.source.len())?;
    let structural_hash_bytes = num(p.seal_bytes())?;
    #[cfg(feature = "runtime-mixed-csc-experimental")]
    let price_hash_bytes = if extra.is_some() {
        csc::PRICE_BYTES_CSC
    } else {
        PRICE_BYTES
    };
    #[cfg(not(feature = "runtime-mixed-csc-experimental"))]
    let price_hash_bytes = PRICE_BYTES;
    #[cfg(feature="runtime-mixed-array-experimental")] let price_hash_bytes=if array.is_some(){array::PRICE_BYTES_ARRAY}else{price_hash_bytes}; let source_hash_blocks = sha_blocks(source_hash_bytes)?;
    #[cfg(feature="runtime-mixed-array-experimental")] let numeric_hash_blocks=if array.is_some(){array_numeric_blocks}else{sum([times(5,q.sites)?,times(5,input_records)?,times(4,q.inst)?,times(4,q.binds)?])?}; #[cfg(not(feature="runtime-mixed-array-experimental"))] let numeric_hash_blocks = sum([
        times(5, q.sites)?,
        times(5, input_records)?,
        times(4, q.inst)?,
        times(4, q.binds)?,
    ])?;
    let structural_hash_blocks = sha_blocks(structural_hash_bytes)?;
    let price_hash_blocks = sha_blocks(price_hash_bytes)?;
    let hash_work = plus(
        times(
            64,
            sum([
                source_hash_blocks,
                numeric_hash_blocks,
                structural_hash_blocks,
                price_hash_blocks,
            ])?,
        )?,
        sum([
            source_hash_bytes,
            numeric_hash_bytes,
            structural_hash_bytes,
            price_hash_bytes,
        ])?,
    )?;
    let admission_metadata_work = sum([
        times(64, f)?,
        32,
        times(16, sum([q.sites, input_records, q.inst, q.binds])?)?,
        times(8, plus(structural_hash_bytes, price_hash_bytes)?)?,
        96,
    ])?;
    #[cfg(feature = "runtime-mixed-csc-experimental")]
    let admission_metadata_work = if let Some(e) = extra {
        plus(admission_metadata_work, e.table_work)?
    } else {
        admission_metadata_work
    };
    let admission_work = sum([
        root_binding_work,
        initial_ledger_work,
        initial_reference_work,
        4,
        hash_work,
        admission_metadata_work,
    ])?;
    #[cfg(feature = "runtime-mixed-csc-experimental")]
    let admission_work = if let Some(e) = extra {
        plus(admission_work, e.canonical_admission_work)?
    } else {
        admission_work
    };
    #[cfg(feature="runtime-mixed-array-experimental")] let admission_work=if let Some(e)=array{plus(admission_work,e.dense_ingress_extra_work)?}else{admission_work}; let total_work = plus(admission_work, execution_work)?;
    need(total_work <= WORK, "C7_PRICE_LIMIT")?;
    Ok(MixedPriceV1 {
        compile_work: compile.work,
        compile_payload: compile.payload_bytes,
        source_bytes: source_hash_bytes,
        source_fragments: num(p.fragments().len())?,
        sites: q.sites,
        input_records,
        instructions: q.inst,
        bindings: q.binds,
        weighted_bindings,
        blocks: q.blocks,
        edges: q.edges,
        maps: q.static_maps,
        closure_limit: q.closure_limit,
        closure_passes: q.closure_passes,
        declared_roots: f,
        final_slots,
        max_region_instructions,
        max_ingress_bytes,
        generated_bytes: q.generated,
        legacy_payload_without_ingress: q.legacy_p,
        edge_payload: q.edge_p,
        execution_metadata_payload,
        response_metadata: 0,
        root_binding_work,
        initial_ledger_work,
        initial_reference_work,
        execution_base_work,
        execution_layout_work,
        execution_dispatch_work,
        execution_probe_work,
        execution_transition_work,
        execution_instruction_work,
        execution_binding_work,
        execution_edge_work,
        execution_result_work,
        source_hash_blocks,
        numeric_hash_blocks,
        structural_hash_blocks,
        price_hash_blocks,
        source_hash_bytes,
        numeric_hash_bytes,
        structural_hash_bytes,
        price_hash_bytes,
        hash_work,
        admission_metadata_work,
        admission_work,
        execution_work,
        total_work,
        payload_without_ingress,
    })
}
pub(super) struct ProductionPlan {
    pub(super) structural: sealed::VerifiedMixedPlanV1,
    pub(super) price: MixedPriceV1,
    pub(super) price_id: [u8; 32],
    witness: Option<[u8; 32]>,
}
impl ProductionPlan {
    pub(super) fn new(
        structural: sealed::VerifiedMixedPlanV1,
        compile: MixedCompileQuoteV1,
    ) -> M<Self> {
        let price = actual_price(&structural, compile)?;
        let price_id = price_digest(structural.seal_id(), &price)?;
        let mut p = Self {
            structural,
            price,
            price_id,
            witness: None,
        };
        issue_control_witness(&mut p.witness, price_id);
        Ok(p)
    }
    pub(super) fn admit<'a>(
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
impl sealed::AdmissionPolicy for ProductionPlan {
    type Quote = MixedJobQuoteV1;
    fn before_bind(&self, limits: JobLimits) -> M<()> {
        need(
            limits.work >= self.price.admission_work,
            "C7_ADMISSION_WORK_LIMIT",
        )
    }
    fn check(
        &self,
        old: &MixedQuote,
        limits: JobLimits,
        control_limits: ControlLimits,
    ) -> M<Self::Quote> {
        check_common_price(&self.price, old, limits, control_limits)
    }
    fn verify_price(&self) -> M<()> {
        need(
            price_digest(self.structural.seal_id(), &self.price)? == self.price_id,
            "C7_PRICE_IDENTITY",
        )?;
        verify_control_witness(self.witness, self.price_id)
    }
}

#[cfg(test)]
mod tests;

#[cfg(feature = "runtime-mixed-csc-experimental")]
pub(super) mod csc;

fn check_common_price(
    price: &MixedPriceV1,
    old: &MixedQuote,
    limits: JobLimits,
    control_limits: ControlLimits,
) -> M<MixedJobQuoteV1> {
    let q = price.quote(old.ingress)?;
    for (used, cap, code) in [
        (q.backing_bytes, limits.resident_bytes, "C7_BACKING_LIMIT"),
        (q.total_work, limits.work, "C7_WORK_LIMIT"),
        (q.payload_bytes, limits.payload_bytes, "C7_PAYLOAD_LIMIT"),
        (q.response_bytes, limits.response_bytes, "C7_RESPONSE_LIMIT"),
    ] {
        need(used <= cap, code)?;
    }
    control_limits.admits(old)?;
    Ok(q)
}

#[cfg(feature = "runtime-mixed-array-experimental")]
pub(super) mod array;
