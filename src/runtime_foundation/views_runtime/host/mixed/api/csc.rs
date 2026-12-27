//! Explicit opt-in CSC profile: immutable build/seal and one transactional mixed host execution.
use super::super::super::canonical_csc::MixedCscInputSpecV1;
use super::super::price::csc::CscProductionPlan;
pub use super::super::price::csc::MixedCscPriceV1;
use super::*;
pub use crate::runtime_foundation::views_runtime::csc_proof::{
    CscProofReceiptV1, NativeSpmvReceiptV1,
};

pub struct MixedCscBuilderV1<'a>(DraftTapeV1<'a>);
impl<'a> Default for MixedCscBuilderV1<'a> {
    fn default() -> Self {
        Self::new()
    }
}
impl<'a> MixedCscBuilderV1<'a> {
    pub fn new() -> Self {
        Self(DraftTapeV1::new())
    }
    pub fn numeric(&mut self, raw: &'a str) -> D<MixedPieceV1> {
        self.0
            .numeric(raw)
            .map(MixedPieceV1)
            .map_err(MixedDiagnosticV1::draft)
    }
    pub fn compile_quote(&self) -> D<MixedCompileQuoteV1> {
        price::compile_price(self.0.tape_bytes())
            .map_err(|f| MixedDiagnosticV1::failure(MixedStageV1::Compile, f, None))
    }
    /// Compile and seal the separate bounded CSC/Dense profile. CSC values are
    /// immutable ingress roots; native SpMV borrows canonical buffers in place.
    pub fn compile(
        self,
        root: MixedSequenceV1,
        child: MixedDefinitionV1,
        specs: &[MixedCscInputSpecV1],
        cancel: &AtomicBool,
    ) -> D<VerifiedMixedCscPlanV1> {
        if cancel.load(Ordering::Acquire) {
            return Err(MixedDiagnosticV1::root(
                MixedStageV1::Compile,
                "R_CANCELLED",
            ));
        }
        let compile = self.compile_quote()?;
        let issued = builder::finish_catalog(self.0, root.0, child.0, CatalogRef::Csc(specs))
            .map_err(MixedDiagnosticV1::compile)?;
        let map = issued.fragments().to_vec();
        let structural = sealed::seal(issued).map_err(|f| {
            let origin = builder::map_span(&map, f.span);
            MixedDiagnosticV1::failure(MixedStageV1::Seal, f, origin)
        })?;
        let plan = CscProductionPlan::new(structural, compile)
            .map_err(|f| MixedDiagnosticV1::failure(MixedStageV1::Seal, f, None))?;
        if cancel.load(Ordering::Acquire) {
            return Err(MixedDiagnosticV1::root(
                MixedStageV1::Compile,
                "R_CANCELLED",
            ));
        }
        Ok(VerifiedMixedCscPlanV1(Arc::new(plan)))
    }
}
#[derive(Clone)]
pub struct VerifiedMixedCscPlanV1(Arc<CscProductionPlan>);
impl fmt::Debug for VerifiedMixedCscPlanV1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VerifiedMixedCscPlanV1")
            .field("identity", &self.identity())
            .field("price_id", &self.price_id())
            .finish_non_exhaustive()
    }
}
impl VerifiedMixedCscPlanV1 {
    pub fn source_sha256(&self) -> [u8; 32] {
        self.0.structural.core().digest
    }
    pub fn request_id(&self) -> [u8; 32] {
        self.0.structural.request_id()
    }
    pub fn identity(&self) -> [u8; 32] {
        self.0.structural.seal_id()
    }
    pub fn price_id(&self) -> [u8; 32] {
        self.0.price_id
    }
    pub fn price(&self) -> &MixedCscPriceV1 {
        &self.0.price
    }
    pub fn request_bytes(&self) -> u64 {
        self.0.structural.request_bytes() as u64
    }
    pub fn structural_bytes(&self) -> u64 {
        self.0.structural.seal_bytes() as u64
    }
    /// Hypothetical full deduplicated ingress capacity, not actual admission.
    pub fn quote(&self, ingress_bytes: u64) -> D<MixedJobQuoteV1> {
        self.0
            .price
            .common
            .quote(ingress_bytes)
            .map_err(|f| MixedDiagnosticV1::failure(MixedStageV1::Run, f, None))
    }
    /// Atomic staged execution through the common mixed driver/region VM.
    /// A CSC root is canonically checked once per declared ingress name;
    /// subsequent aliases and native operands are proven by immutable owner.
    /// Cancellation is cooperative at the original mixed runtime poll sites.
    pub fn execute(
        &self,
        values: &[(String, Handle)],
        limits: MixedJobLimitsV1,
        cancel: &AtomicBool,
    ) -> D<MixedCscResultV1> {
        let attempted = runtime::run_csc_priced(&self.0, values, limits, &mut |_| {
            cancel.load(Ordering::Acquire)
        });
        let r = attempted.result.map_err(|f| {
            let mut diagnostic = MixedDiagnosticV1::execution(f, self.0.structural.fragments());
            // The common cursor names occurrences on call/return nodes.
            // The CSC profile also identifies the active call on failures
            // inside a child numeric region, using the actual frame ID.
            if diagnostic.frame_depth > 0 && diagnostic.occurrence.is_none() {
                diagnostic.occurrence = Some(diagnostic.frame_call_id);
            }
            diagnostic
        })?;
        let quote = attempted
            .production_quote
            .ok_or_else(|| MixedDiagnosticV1::root(MixedStageV1::Run, "C7_PRICE_IDENTITY"))?;
        let (csc_proof, native_spmv) = attempted
            .csc_receipts
            .ok_or_else(|| MixedDiagnosticV1::root(MixedStageV1::Run, "C8_CSC_PROVENANCE"))?;
        debug_assert_eq!(
            (r.receipt.quote.ingress, r.receipt.quote.backing),
            (quote.ingress_bytes, quote.backing_bytes)
        );
        let _ = attempted.evidence;
        let common = MixedReceiptV1 {
            schema: 1,
            request_id: self.request_id(),
            price_id: self.price_id(),
            quote,
            progress: MixedProgressV1::from(r.receipt.progress),
            storage: MixedStorageV1::from(r.receipt.storage),
            census_cuts: r.receipt.census_cuts as u64,
            census_candidates: r.receipt.census_candidates as u64,
            census_references: attempted.scalars.references as u64,
            ingress_unique_roots: attempted.ingress_unique_roots as u64,
        };
        Ok(MixedCscResultV1 {
            bindings: r.bindings,
            receipt: MixedCscReceiptV1 {
                common,
                csc_proof,
                native_spmv,
            },
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MixedCscReceiptV1 {
    pub common: MixedReceiptV1,
    pub csc_proof: CscProofReceiptV1,
    pub native_spmv: NativeSpmvReceiptV1,
}
#[derive(Debug)]
pub struct MixedCscResultV1 {
    bindings: BTreeMap<String, Handle>,
    pub receipt: MixedCscReceiptV1,
}
impl MixedCscResultV1 {
    pub fn get(&self, name: &str) -> Option<&Handle> {
        self.bindings.get(name)
    }
    pub fn bindings(&self) -> impl Iterator<Item = (&str, &Handle)> {
        self.bindings.iter().map(|(n, h)| (n.as_str(), h))
    }
    pub fn into_bindings(self) -> BTreeMap<String, Handle> {
        self.bindings
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn seq(parts: impl IntoIterator<Item = MixedPieceV1>) -> MixedSequenceV1 {
        let mut s = MixedSequenceV1::new();
        for p in parts {
            s.push(p).unwrap();
        }
        s
    }
    fn specs() -> [MixedCscInputSpecV1; 7] {
        [
            MixedCscInputSpecV1::csc("A", [3, 2], 4, 88),
            MixedCscInputSpecV1::csc("B", [3, 2], 4, 88),
            MixedCscInputSpecV1::dense("H", [1, 3], 24, false),
            MixedCscInputSpecV1::dense("X", [2, 1], 16, false),
            MixedCscInputSpecV1::dense("Y", [3, 1], 24, false),
            MixedCscInputSpecV1::dense("Z", [1, 1], 8, false),
            MixedCscInputSpecV1::dense("N", [1, 1], 8, false),
        ]
    }
    fn draft(
        child_raw: &str,
        max: u64,
    ) -> (MixedCscBuilderV1<'_>, MixedSequenceV1, MixedDefinitionV1) {
        let mut t = MixedCscBuilderV1::new();
        let pre = t.numeric("SavedY=Y;M=B;P=Z;").unwrap();
        let sense = t.numeric("P=gemm_f64(H,Y);").unwrap();
        let yes = t.numeric("M=A;").unwrap();
        let no = t.numeric("M=B;").unwrap();
        let post = t.numeric("Out=Y;").unwrap();
        let child = t.numeric(child_raw).unwrap();
        let branch = MixedPieceV1::if_else("P", "Z", seq([yes]), seq([no])).unwrap();
        let call = MixedPieceV1::call("step", &["M", "X"], "Y").unwrap();
        let root = seq([
            pre,
            MixedPieceV1::repeat("N", max, seq([sense, branch, call])).unwrap(),
            post,
        ]);
        let child = MixedDefinitionV1::new("step", &["U", "V"], "R", seq([child])).unwrap();
        (t, root, child)
    }
    fn compile(child: &str, max: u64, specs: &[MixedCscInputSpecV1]) -> D<VerifiedMixedCscPlanV1> {
        let (t, r, c) = draft(child, max);
        t.compile(r, c, specs, &AtomicBool::new(false))
    }
    fn reset() {
        take_compiler_observations();
        take_source_ownership_count();
        take_control_issues();
        crate::runtime_foundation::views_runtime::region_execution::observer::take();
    }
    fn no_vm() {
        let o = crate::runtime_foundation::views_runtime::region_execution::observer::take();
        assert_eq!((o.entries, o.evals, o.bindings, o.inserts), (0, 0, 0, 0));
    }
    #[test]
    fn a02_02_csc_profile_actual_static_issue_cold_and_pricing() {
        for max in [6, 0] {
            reset();
            let p = compile("R=spmv(U,V);", max, &specs()).unwrap();
            assert_eq!(take_compiler_observations(), (6, 12, 0));
            assert_eq!(take_source_ownership_count(), 1);
            assert_eq!(take_control_issues(), 2);
            no_vm();
            let core = p.0.structural.core();
            assert_eq!(core.catalog().profile(), 2);
            assert!(core.specs.is_empty());
            let mut spmv = 0;
            for plan in core.plans.values() {
                assert_eq!(plan.version, 8);
                assert!(Arc::ptr_eq(&plan.source, &core.source));
                assert!(verify_compiler_witness(plan).is_ok());
                assert!(
                    plan.inst
                        .iter()
                        .all(|i| i.desc.kind != Kind::CscF64 || matches!(i.op, Op::Input(_)))
                );
                spmv += plan
                    .inst
                    .iter()
                    .filter(|i| matches!(i.op, Op::NativeSpmv(..)))
                    .count();
            }
            assert_eq!(spmv, 1);
            assert_eq!(core.stat.closure.ranks, [8, 16, 24, 88]);
            assert_eq!((core.stat.closure.limit, core.stat.closure.passes), (31, 1));
            let price = p.price();
            assert_eq!(
                (
                    price.common.sites,
                    price.common.input_records,
                    price.common.instructions,
                    price.common.bindings
                ),
                (6, 49, 51, 8)
            );
            assert_eq!(
                (
                    price.canonical_admission_work,
                    price.csc_execution_guard_work
                ),
                (240, 40 * (52 + 113 * max))
            );
            assert_eq!(
                (
                    price.native_apply_extra_work,
                    price.native_apply_calls_max,
                    price.native_apply_terms_max,
                    price.native_apply_output_bytes_max
                ),
                (68 * max, max, 4 * max, 24 * max)
            );
            assert_eq!(price.common.generated_bytes, 32 * max);
            assert_eq!(p.quote(240).unwrap().backing_bytes, 240 + 32 * max);
            assert_eq!(take_compiler_observations(), (0, 0, 0));
            no_vm();
        }
    }
    #[test]
    fn a02_02_csc_static_refusals_no_runtime() {
        for (raw, code) in [
            ("R=spmv(V,U);", "R_A02_SPMV_SHAPE"),
            ("R=sparse_coo_f64(U);", "C7_PROFILE"),
            ("R=cow_set_f64(U,1,1,2);", "C7_PROFILE"),
            ("R=gemm_f64(U,V);", "C7_PROFILE"),
            ("R=sparse(U,3,2);", "C7_PROFILE"),
            ("R=U(:,1);", "C7_PROFILE"),
        ] {
            reset();
            let d = compile(raw, 0, &specs()).unwrap_err();
            assert_eq!(
                (d.code, d.stage, d.kernels_started),
                (code, MixedStageV1::Compile, 0),
                "{raw}"
            );
            assert_eq!(take_compiler_observations().2, 0);
            no_vm();
        }
        for (spec, code) in [
            (MixedCscInputSpecV1::csc("A", [0, 2], 4, 88), "R_A03B_SHAPE"),
            (
                MixedCscInputSpecV1::csc("A", [3, 2], 7, 136),
                "R_A03B_SHAPE",
            ),
            (
                MixedCscInputSpecV1::csc("A", [3, 2], 4, 80),
                "R_A03B_LAYOUT",
            ),
        ] {
            reset();
            let mut ss = specs();
            ss[0] = spec;
            let d = compile("R=spmv(U,V);", 6, &ss).unwrap_err();
            assert_eq!(
                (d.code, d.stage, d.kernels_started),
                (code, MixedStageV1::Compile, 0)
            );
            assert_eq!(take_compiler_observations(), (0, 0, 0));
            no_vm();
        }
        reset();
        let (t, r, c) = draft("R=spmv(U,V);", 6);
        let d = t
            .compile(r, c, &specs(), &AtomicBool::new(true))
            .unwrap_err();
        assert_eq!(
            (d.code, d.stage, d.kernels_started),
            ("R_CANCELLED", MixedStageV1::Compile, 0)
        );
        assert_eq!(take_compiler_observations(), (0, 0, 0));
        no_vm();
    }

    fn csc_a() -> Handle {
        Handle::csc_canonical([3, 2], vec![0, 2, 3], vec![0, 2, 1], le(&[0.5, 1., -0.5])).unwrap()
    }
    fn le(xs: &[f64]) -> Vec<u8> {
        xs.iter()
            .flat_map(|x| x.to_le_bytes())
            .collect::<Vec<_>>()
            .into_boxed_slice()
            .into_vec()
    }
    fn dense(shape: [u64; 2], v: Vec<f64>) -> Handle {
        Handle::dense(shape, v).unwrap()
    }
    fn inputs(a: Handle, b: Handle, n: f64) -> Named {
        vec![
            ("A".into(), a),
            ("B".into(), b),
            ("H".into(), dense([1, 3], vec![1., 0., 0.])),
            ("X".into(), dense([2, 1], vec![2., -4.])),
            ("Y".into(), dense([3, 1], vec![-1., 0., 0.])),
            ("Z".into(), dense([1, 1], vec![0.])),
            ("N".into(), dense([1, 1], vec![n])),
        ]
    }
    fn csc_b() -> Handle {
        Handle::csc_canonical(
            [3, 2],
            vec![0, 2, 4],
            vec![0, 1, 1, 2],
            le(&[-1., 0.25, 0.5, -0.5]),
        )
        .unwrap()
    }
    fn padded_a(m: usize) -> Handle {
        let mut rows = Vec::with_capacity(m);
        rows.extend([0, 2, 1]);
        let mut raw = Vec::with_capacity(8 * m);
        raw.extend(le(&[0.5, 1., -0.5]));
        let c = Csc::from_owned_sum_drop(
            Shape::new(&[3, 2], Policy::default()).unwrap(),
            vec![0, 2, 3],
            rows,
            raw,
            Policy::default(),
        )
        .unwrap();
        Handle(Arc::new(Value::SparseCsc(c)))
    }
    fn proof_reset() {
        reset();
        crate::runtime_foundation::views_runtime::csc_proof::observer::take();
    }
    #[test]
    fn a02_02_csc_actual_ingress_alias_capacity_and_provenance_no_vm() {
        use crate::runtime_foundation::views_runtime::csc_proof::{self, CscExecution};
        let p = compile("R=spmv(U,V);", 6, &specs()).unwrap();
        let same = csc_a();
        for (a, b, f, t, visible) in [
            (csc_a(), csc_b(), 240, 2, 160),
            (same.clone(), same.clone(), 152, 1, 144),
            (padded_a(4), csc_b(), 256, 2, 160),
        ] {
            let v = inputs(a.clone(), b.clone(), 0.);
            proof_reset();
            let (ad, q) =
                p.0.admit(
                    &v,
                    JobLimits::default(),
                    ControlLimits::default(),
                    &mut |_| false,
                )
                .unwrap();
            assert_eq!(
                (ad.fixed.bytes, q.ingress_bytes, q.backing_bytes),
                (f, f, f + 192)
            );
            let c = CscExecution::new(
                ad.fixed.values.iter().map(|h| &h.0),
                ad.csc_ingress.unwrap(),
                p.price().csc_execution_guard_work,
                [6, 24, 144],
            )
            .unwrap();
            let (r, native) = c.receipts().unwrap();
            assert_eq!(
                (
                    r.ingress_scans,
                    r.ingress_visible_bytes,
                    r.unique_roots,
                    r.membership_checks
                ),
                (2, visible, t, 0)
            );
            assert_eq!(native, csc_proof::NativeSpmvReceiptV1::default());
            assert!(c.check(&a.0, None, ROOT).is_ok());
            assert!(c.check(&b.0, None, ROOT).is_ok());
            let (r, _) = c.receipts().unwrap();
            assert_eq!(
                (r.membership_checks, r.membership_comparisons),
                (2, if t == 1 { 2 } else { 3 })
            );
            let foreign = csc_a();
            assert_eq!(
                c.check(&foreign.0, None, ROOT).unwrap_err().kind,
                "C8_CSC_PROVENANCE"
            );
            let observed = csc_proof::observer::take();
            assert_eq!(
                (
                    observed.ingress_scans,
                    observed.membership_checks,
                    observed.membership_comparisons
                ),
                (2, 3, if t == 1 { 3 } else { 5 })
            );
            assert_eq!(take_compiler_observations(), (0, 0, 0));
            no_vm();
        }
    }
    #[test]
    fn a02_02_csc_ingress_precedence_early_work_and_post_count_no_vm() {
        use crate::runtime_foundation::views_runtime::csc_proof::observer;
        let p = compile("R=spmv(U,V);", 6, &specs()).unwrap();
        let malformed = {
            let c = Csc::from_wire(
                Shape::new(&[3, 2], Policy::default()).unwrap(),
                &[0, 2, 3],
                &[0, 2, 1],
                &le(&[0.5, -0., -0.5]),
                Endian::Little,
                FloatPolicy::Finite,
                Policy::default(),
            )
            .unwrap();
            Handle(Arc::new(Value::SparseCsc(c)))
        };
        let wrong_shape = Handle::csc_canonical(
            [3, 3],
            vec![0, 2, 3, 3],
            vec![0, 2, 1],
            le(&[0.5, 1., -0.5]),
        )
        .unwrap();
        let wrong_count = Handle::csc_canonical(
            [3, 2],
            vec![0, 3, 5],
            vec![0, 1, 2, 0, 1],
            le(&[1., 2., 3., 4., 5.]),
        )
        .unwrap();
        let valid = inputs(csc_a(), csc_b(), 0.);
        let q = p.quote(240).unwrap();
        let exact = JobLimits {
            resident_bytes: q.backing_bytes,
            work: q.total_work,
            payload_bytes: q.payload_bytes,
            response_bytes: 0,
        };
        let fail = |v: &Named, limits: JobLimits, code: &str, phase: StaticPhase, scans: u64| {
            proof_reset();
            let mut last = None;
            let d =
                p.0.admit(v, limits, ControlLimits::default(), &mut |step| {
                    last = Some(step);
                    false
                })
                .unwrap_err();
            assert_eq!(
                (d.kind, d.span, d.kernels_started, last),
                (code, ROOT, 0, Some(phase))
            );
            let o = observer::take();
            assert_eq!(
                (o.ingress_scans, o.membership_checks, o.native_attempts),
                (scans, 0, 0)
            );
            assert_eq!(take_compiler_observations(), (0, 0, 0));
            no_vm();
        };
        for (a, code, scans) in [
            (dense([3, 2], vec![0.; 6]), "R_A03B_TYPE", 0),
            (wrong_shape, "R_A03B_SHAPE", 0),
            (wrong_count, "R_A03B_SHAPE", 0),
            (padded_a(5), "R_A03B_LAYOUT", 0),
            (malformed.clone(), "R_A03B_STRUCTURE", 1),
        ] {
            fail(
                &inputs(a, csc_b(), 0.),
                JobLimits::default(),
                code,
                StaticPhase::Entry,
                scans,
            );
        }
        fail(
            &inputs(malformed, csc_b(), 0.),
            JobLimits {
                work: q.admission_work - 1,
                ..exact
            },
            "C7_ADMISSION_WORK_LIMIT",
            StaticPhase::Entry,
            0,
        );
        for (limit, code) in [
            (
                JobLimits {
                    resident_bytes: exact.resident_bytes - 1,
                    ..exact
                },
                "C7_BACKING_LIMIT",
            ),
            (
                JobLimits {
                    work: exact.work - 1,
                    ..exact
                },
                "C7_WORK_LIMIT",
            ),
            (
                JobLimits {
                    payload_bytes: exact.payload_bytes - 1,
                    ..exact
                },
                "C7_PAYLOAD_LIMIT",
            ),
        ] {
            fail(&valid, limit, code, StaticPhase::AfterCount, 2);
        }
        fail(
            &inputs(csc_a(), csc_b(), 7.),
            JobLimits::default(),
            "C6_COUNT",
            StaticPhase::BeforeCount,
            2,
        );
        proof_reset();
        let d = sealed::admit_verified(
            &p.0.structural,
            &valid,
            exact,
            ControlLimits::default(),
            &mut |_| false,
        )
        .unwrap_err();
        assert_eq!(d.kind, "C7_PROFILE");
        assert_eq!(observer::take().ingress_scans, 0);
        no_vm();
        assert!(
            p.0.admit(&valid, exact, ControlLimits::default(), &mut |_| false)
                .is_ok()
        );
        no_vm();
    }
    // Insert within the existing api/csc.rs tests module, followed by frozen CASES.
    mod runtime_tests {
        use super::*;
        use crate::runtime_foundation::views_runtime::{csc_proof, region_execution};
        use crate::value_foundation::take_csc_validate_calls;
        struct Binding {
            name: &'static str,
            owner: &'static str,
            shape: [u64; 2],
            backing: u64,
            words: &'static [u64],
            sparse: Option<(&'static [u64], &'static [u64])>,
        }
        struct Case {
            label: &'static str,
            n: u64,
            quote: MixedJobQuoteV1,
            progress: MixedProgressV1,
            storage: MixedStorageV1,
            proof: CscProofReceiptV1,
            native: NativeSpmvReceiptV1,
            roots: u64,
            cuts: u64,
            candidates: u64,
            references: u64,
            probes: usize,
            transitions: usize,
            inserts: usize,
            bindings: &'static [Binding],
        }
        fn limits(q: MixedJobQuoteV1) -> JobLimits {
            JobLimits {
                resident_bytes: q.backing_bytes,
                work: q.total_work,
                payload_bytes: q.payload_bytes,
                response_bytes: 0,
            }
        }
        fn reset_all() {
            proof_reset();
            take_csc_validate_calls();
            runtime::take_sink_observations();
        }
        fn raw(h: &Handle) -> Vec<u64> {
            if let Ok((_, _, bytes)) = h.as_csc() {
                bytes
                    .as_chunks::<8>()
                    .0
                    .iter()
                    .map(|v| u64::from_le_bytes(*v))
                    .collect()
            } else {
                h.as_f64().unwrap().iter().map(|v| v.to_bits()).collect()
            }
        }
        fn verify_binding(h: &Handle, e: &Binding, label: &str) {
            let d = h.descriptor().unwrap();
            assert_eq!(d.shape, e.shape, "{label} {}", e.name);
            assert_eq!(d.backing_bytes, e.backing, "{label} {}", e.name);
            assert!(!d.column_view);
            assert_eq!(raw(h), e.words, "{label} {}", e.name);
            if let Some((ptr, row)) = e.sparse {
                assert_eq!(
                    (d.kind, d.stored_entries),
                    (ValueKind::Csc, row.len() as u64)
                );
                let (p, r, _) = h.as_csc().unwrap();
                assert_eq!((p, r), (ptr, row));
            } else {
                assert_eq!((d.kind, d.stored_entries), (ValueKind::Dense, 0));
            }
        }
        fn assert_result(r: &MixedCscResultV1, v: &Named, c: &Case) {
            let a = &r.receipt.common;
            assert_eq!(a.quote, c.quote, "{}", c.label);
            assert_eq!(a.progress, c.progress, "{}", c.label);
            assert_eq!(a.storage, c.storage, "{}", c.label);
            assert_eq!(
                (
                    a.census_cuts,
                    a.census_candidates,
                    a.census_references,
                    a.ingress_unique_roots
                ),
                (c.cuts, c.candidates, c.references, c.roots)
            );
            assert_eq!(r.receipt.csc_proof, c.proof, "{}", c.label);
            assert_eq!(r.receipt.native_spmv, c.native, "{}", c.label);
            assert_eq!(r.bindings().count(), c.bindings.len());
            for e in c.bindings {
                let h = r.get(e.name).unwrap();
                verify_binding(h, e, c.label);
                for other in c.bindings {
                    let b = r.get(other.name).unwrap();
                    assert_eq!(
                        h.same_handle(b),
                        e.owner == other.owner,
                        "{} {} {}",
                        c.label,
                        e.name,
                        other.name
                    );
                    assert_eq!(
                        h.shares_backing(b),
                        e.owner == other.owner,
                        "{} {} {}",
                        c.label,
                        e.name,
                        other.name
                    );
                }
                let owner = if e.owner == "Y_ingress" { "Y" } else { e.owner };
                if let Some((_, seed)) = v.iter().find(|(n, _)| n == owner) {
                    assert!(h.same_handle(seed), "{} {}", c.label, e.name);
                } else {
                    assert!(v.iter().all(|(_, seed)| !h.shares_backing(seed)));
                }
            }
        }
        fn legacy_seed() -> (StageResult, Handle) {
            let x = dense([2, 1], vec![2., -4.]);
            let t = Handle::coo(
                [3, 2],
                vec![
                    [3, 1, 1f64.to_bits()],
                    [1, 1, 0.25f64.to_bits()],
                    [2, 2, (-0.5f64).to_bits()],
                    [1, 1, 0.25f64.to_bits()],
                ],
            )
            .unwrap();
            let p = HostPlan::compile(
                PlanKind::Sparse,
                "S=sparse_coo_f64(T);Alias=S;Y=spmv(Alias,X);\n",
                &[
                    InputSpec::coo("T", [3, 2], 4),
                    InputSpec::dense("X", [2, 1], 16, false),
                ],
            )
            .unwrap();
            let stage = execute_stage(
                &p,
                &vec![("T".into(), t), ("X".into(), x.clone())],
                JobLimits::default(),
                &AtomicBool::new(false),
            )
            .unwrap();
            assert_eq!(
                (
                    stage.receipt.producer_peak_local_bytes,
                    stage.receipt.generated_dense_bytes
                ),
                (224, 0)
            );
            let s = stage.get("S").unwrap();
            assert!(s.same_handle(stage.get("Alias").unwrap()));
            assert_eq!(s.descriptor().unwrap().backing_bytes, 88);
            assert_eq!(stage.get("Y").unwrap().as_f64().unwrap(), [1., 2., 2.]);
            (stage, x)
        }
        fn values(c: &Case, stage: &StageResult, legacy_x: &Handle) -> Named {
            let (a, b) = match c.label {
                "empty-A" => (
                    Handle::csc_canonical([3, 2], vec![0, 0, 0], vec![], vec![]).unwrap(),
                    csc_b(),
                ),
                "same-owner-AB" => {
                    let a = csc_a();
                    (a.clone(), a)
                }
                "equal-content-distinct-AB" => (csc_a(), csc_a()),
                "legacy-reserve-A-N1" | "legacy-reserve-A-N2" => {
                    (stage.get("S").unwrap().clone(), csc_b())
                }
                _ => (csc_a(), csc_b()),
            };
            let mut v = inputs(a, b, c.n as f64);
            if c.label.starts_with("legacy-") {
                v.iter_mut().find(|(n, _)| n == "X").unwrap().1 = legacy_x.clone();
            }
            v
        }
        #[test]
        fn a02_02_csc_numeric_actual_reuse_receipts_identity_and_handoff() {
            let (stage, x) = legacy_seed();
            let plan = compile("R=spmv(U,V);", 6, &specs()).unwrap();
            let mut prior: Option<MixedCscResultV1> = None;
            for c in CASES {
                let v = values(c, &stage, &x);
                let before: Vec<_> = v.iter().map(|(_, h)| raw(h)).collect();
                reset_all();
                let r = plan
                    .execute(&v, limits(c.quote), &AtomicBool::new(false))
                    .unwrap_or_else(|e| panic!("{} {e:?}", c.label));
                assert_eq!(take_csc_validate_calls(), 2, "{}", c.label);
                let o = csc_proof::observer::take();
                assert_eq!(
                    (
                        o.ingress_scans,
                        o.membership_checks,
                        o.membership_comparisons
                    ),
                    (2, c.proof.membership_checks, c.proof.membership_comparisons),
                    "{}",
                    c.label
                );
                assert_eq!(
                    (
                        o.native_attempts,
                        o.native_traversals,
                        o.native_terms,
                        o.native_completions
                    ),
                    (c.n, c.n, c.native.terms, c.n)
                );
                let sink = runtime::take_sink_observations();
                assert_eq!(
                    (
                        sink.attempts,
                        sink.verified_admissions,
                        sink.driver_calls,
                        sink.probe_entries,
                        sink.transition_entries
                    ),
                    (1, 1, 1, c.probes, c.transitions)
                );
                assert_eq!(
                    (
                        sink.cut_entries,
                        sink.live_calls,
                        sink.layout_checks,
                        sink.successful_cuts,
                        sink.cut_candidates,
                        sink.cut_references
                    ),
                    (
                        c.cuts as usize,
                        c.cuts as usize,
                        c.references as usize,
                        c.cuts as usize,
                        c.candidates as usize,
                        c.references as usize
                    )
                );
                assert_eq!(
                    (
                        sink.record_initial,
                        sink.record_reserve,
                        sink.record_push,
                        sink.reference_arrays,
                        sink.alias_pair_checks,
                        sink.allocation_calls
                    ),
                    (0, 0, 0, 0, 0, 0)
                );
                let vm = region_execution::observer::take();
                assert_eq!(
                    (vm.entries, vm.evals, vm.bindings, vm.inserts),
                    (
                        c.progress.regions as usize,
                        c.progress.regions as usize,
                        c.progress.regions as usize,
                        c.inserts
                    )
                );
                assert_eq!(
                    take_compiler_observations(),
                    (0, 0, c.progress.regions as usize)
                );
                assert_result(&r, &v, c);
                assert_eq!(v.iter().map(|(_, h)| raw(h)).collect::<Vec<_>>(), before);
                if let Some(old) = &prior {
                    assert_eq!(old.get("Out").unwrap().as_f64().unwrap(), [-1., 0., 0.]);
                }
                if c.n == 0 {
                    prior = Some(r);
                } else if c.label == "legacy-reserve-A-N2" {
                    let out = r.get("Out").unwrap().clone();
                    let consumer = RepeatPlan::compile(
                        "Initial=X;\nrepeat(N,1)\nX=gemm_f64(X,K);\nend\nY=X;\n",
                        &[
                            InputSpec::dense("X", [3, 1], 24, false),
                            InputSpec::dense("K", [1, 1], 8, false),
                            InputSpec::dense("N", [1, 1], 8, false),
                        ],
                    )
                    .unwrap();
                    let consumed = execute_repeat(
                        &consumer,
                        &vec![
                            ("X".into(), out.clone()),
                            ("K".into(), dense([1, 1], vec![0.5])),
                            ("N".into(), dense([1, 1], vec![1.])),
                        ],
                        &[],
                        JobLimits::default(),
                        &AtomicBool::new(false),
                    )
                    .unwrap();
                    assert!(consumed.get("Initial").unwrap().same_handle(&out));
                    assert_eq!(
                        consumed.get("Y").unwrap().as_f64().unwrap(),
                        [-1., -0.75, 1.]
                    );
                    assert!(r.get("A").unwrap().same_handle(stage.get("S").unwrap()));
                }
            }
        }
        // Append the exact CASES note here; then further runtime control note and closing brace.

        // Independent frozen public oracle data, generated before any runtime result was consumed.
        const CASES: &[Case] = &[
            Case {
                label: "base-0",
                n: 0,
                quote: MixedJobQuoteV1 {
                    ingress_bytes: 240,
                    backing_bytes: 432,
                    admission_work: 240142,
                    execution_work: 306825,
                    total_work: 546967,
                    payload_bytes: 33768,
                    response_bytes: 0,
                },
                progress: MixedProgressV1 {
                    kernels: 0,
                    regions: 2,
                    started: 0,
                    returned: 0,
                    latches: 0,
                    predicates: 0,
                    peak: 240,
                    final_live: 240,
                    edge_pairs: 31,
                    edges: 3,
                    max_depth: 0,
                    frame_copy_bytes: 0,
                    return_copy_bytes: 0,
                },
                storage: MixedStorageV1 {
                    cow_copied_bytes: 0,
                    cow_detaches: 0,
                    cow_written_bytes: 0,
                    created_dense_buffers: 0,
                    created_dense_capacity: 0,
                    gemm_adopted_buffers: 0,
                    gemm_borrowed_bytes: 0,
                    gemm_calls: 0,
                    gemm_coeff_sum: 0,
                    gemm_input_copy_bytes: 0,
                    gemm_output_bytes: 0,
                    gemm_scratch_heap_peak: 0,
                    gemm_work: 0,
                    plan_literal_capacity: 0,
                    plan_literal_refs: 0,
                    view_adapter_bytes: 0,
                    view_adapter_calls: 0,
                    view_numeric_bytes_copied: 0,
                    view_ops: 0,
                },
                proof: CscProofReceiptV1 {
                    ingress_scans: 2,
                    ingress_visible_bytes: 160,
                    membership_checks: 52,
                    membership_comparisons: 84,
                    unique_roots: 2,
                },
                native: NativeSpmvReceiptV1 {
                    adopted_buffers: 0,
                    borrowed_csc_bytes: 0,
                    borrowed_rhs_bytes: 0,
                    calls: 0,
                    dense_square_bytes: 0,
                    input_copy_bytes: 0,
                    output_bytes: 0,
                    output_copy_bytes: 0,
                    scratch_heap_peak: 0,
                    terms: 0,
                },
                roots: 7,
                cuts: 5,
                candidates: 66,
                references: 101,
                probes: 43,
                transitions: 10,
                inserts: 4,
                bindings: &[
                    Binding {
                        name: "A",
                        owner: "A",
                        shape: [3, 2],
                        backing: 72,
                        words: &[0x3fe0000000000000, 0x3ff0000000000000, 0xbfe0000000000000],
                        sparse: Some((&[0, 2, 3], &[0, 2, 1])),
                    },
                    Binding {
                        name: "B",
                        owner: "B",
                        shape: [3, 2],
                        backing: 88,
                        words: &[
                            0xbff0000000000000,
                            0x3fd0000000000000,
                            0x3fe0000000000000,
                            0xbfe0000000000000,
                        ],
                        sparse: Some((&[0, 2, 4], &[0, 1, 1, 2])),
                    },
                    Binding {
                        name: "H",
                        owner: "H",
                        shape: [1, 3],
                        backing: 24,
                        words: &[0x3ff0000000000000, 0x0000000000000000, 0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "M",
                        owner: "B",
                        shape: [3, 2],
                        backing: 88,
                        words: &[
                            0xbff0000000000000,
                            0x3fd0000000000000,
                            0x3fe0000000000000,
                            0xbfe0000000000000,
                        ],
                        sparse: Some((&[0, 2, 4], &[0, 1, 1, 2])),
                    },
                    Binding {
                        name: "N",
                        owner: "N",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Out",
                        owner: "Y_ingress",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0xbff0000000000000, 0x0000000000000000, 0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "P",
                        owner: "Z",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "SavedY",
                        owner: "Y_ingress",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0xbff0000000000000, 0x0000000000000000, 0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "X",
                        owner: "X",
                        shape: [2, 1],
                        backing: 16,
                        words: &[0x4000000000000000, 0xc010000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Y",
                        owner: "Y_ingress",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0xbff0000000000000, 0x0000000000000000, 0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Z",
                        owner: "Z",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x0000000000000000],
                        sparse: None,
                    },
                ],
            },
            Case {
                label: "base-1",
                n: 1,
                quote: MixedJobQuoteV1 {
                    ingress_bytes: 240,
                    backing_bytes: 432,
                    admission_work: 240142,
                    execution_work: 306825,
                    total_work: 546967,
                    payload_bytes: 33768,
                    response_bytes: 0,
                },
                progress: MixedProgressV1 {
                    kernels: 2,
                    regions: 5,
                    started: 1,
                    returned: 1,
                    latches: 1,
                    predicates: 1,
                    peak: 272,
                    final_live: 272,
                    edge_pairs: 96,
                    edges: 11,
                    max_depth: 1,
                    frame_copy_bytes: 0,
                    return_copy_bytes: 0,
                },
                storage: MixedStorageV1 {
                    cow_copied_bytes: 0,
                    cow_detaches: 0,
                    cow_written_bytes: 0,
                    created_dense_buffers: 2,
                    created_dense_capacity: 32,
                    gemm_adopted_buffers: 1,
                    gemm_borrowed_bytes: 48,
                    gemm_calls: 1,
                    gemm_coeff_sum: 12,
                    gemm_input_copy_bytes: 0,
                    gemm_output_bytes: 8,
                    gemm_scratch_heap_peak: 0,
                    gemm_work: 13,
                    plan_literal_capacity: 0,
                    plan_literal_refs: 0,
                    view_adapter_bytes: 0,
                    view_adapter_calls: 0,
                    view_numeric_bytes_copied: 0,
                    view_ops: 0,
                },
                proof: CscProofReceiptV1 {
                    ingress_scans: 2,
                    ingress_visible_bytes: 160,
                    membership_checks: 140,
                    membership_comparisons: 203,
                    unique_roots: 2,
                },
                native: NativeSpmvReceiptV1 {
                    adopted_buffers: 1,
                    borrowed_csc_bytes: 72,
                    borrowed_rhs_bytes: 16,
                    calls: 1,
                    dense_square_bytes: 0,
                    input_copy_bytes: 0,
                    output_bytes: 24,
                    output_copy_bytes: 0,
                    scratch_heap_peak: 0,
                    terms: 3,
                },
                roots: 7,
                cuts: 13,
                candidates: 177,
                references: 268,
                probes: 105,
                transitions: 29,
                inserts: 7,
                bindings: &[
                    Binding {
                        name: "A",
                        owner: "A",
                        shape: [3, 2],
                        backing: 72,
                        words: &[0x3fe0000000000000, 0x3ff0000000000000, 0xbfe0000000000000],
                        sparse: Some((&[0, 2, 3], &[0, 2, 1])),
                    },
                    Binding {
                        name: "B",
                        owner: "B",
                        shape: [3, 2],
                        backing: 88,
                        words: &[
                            0xbff0000000000000,
                            0x3fd0000000000000,
                            0x3fe0000000000000,
                            0xbfe0000000000000,
                        ],
                        sparse: Some((&[0, 2, 4], &[0, 1, 1, 2])),
                    },
                    Binding {
                        name: "H",
                        owner: "H",
                        shape: [1, 3],
                        backing: 24,
                        words: &[0x3ff0000000000000, 0x0000000000000000, 0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "M",
                        owner: "A",
                        shape: [3, 2],
                        backing: 72,
                        words: &[0x3fe0000000000000, 0x3ff0000000000000, 0xbfe0000000000000],
                        sparse: Some((&[0, 2, 3], &[0, 2, 1])),
                    },
                    Binding {
                        name: "N",
                        owner: "N",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x3ff0000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Out",
                        owner: "Y_generated",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0x3ff0000000000000, 0x4000000000000000, 0x4000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "P",
                        owner: "P_generated",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0xbff0000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "SavedY",
                        owner: "Y_ingress",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0xbff0000000000000, 0x0000000000000000, 0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "X",
                        owner: "X",
                        shape: [2, 1],
                        backing: 16,
                        words: &[0x4000000000000000, 0xc010000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Y",
                        owner: "Y_generated",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0x3ff0000000000000, 0x4000000000000000, 0x4000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Z",
                        owner: "Z",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x0000000000000000],
                        sparse: None,
                    },
                ],
            },
            Case {
                label: "base-2",
                n: 2,
                quote: MixedJobQuoteV1 {
                    ingress_bytes: 240,
                    backing_bytes: 432,
                    admission_work: 240142,
                    execution_work: 306825,
                    total_work: 546967,
                    payload_bytes: 33768,
                    response_bytes: 0,
                },
                progress: MixedProgressV1 {
                    kernels: 4,
                    regions: 8,
                    started: 2,
                    returned: 2,
                    latches: 2,
                    predicates: 2,
                    peak: 296,
                    final_live: 272,
                    edge_pairs: 161,
                    edges: 19,
                    max_depth: 1,
                    frame_copy_bytes: 0,
                    return_copy_bytes: 0,
                },
                storage: MixedStorageV1 {
                    cow_copied_bytes: 0,
                    cow_detaches: 0,
                    cow_written_bytes: 0,
                    created_dense_buffers: 4,
                    created_dense_capacity: 64,
                    gemm_adopted_buffers: 2,
                    gemm_borrowed_bytes: 96,
                    gemm_calls: 2,
                    gemm_coeff_sum: 24,
                    gemm_input_copy_bytes: 0,
                    gemm_output_bytes: 16,
                    gemm_scratch_heap_peak: 0,
                    gemm_work: 26,
                    plan_literal_capacity: 0,
                    plan_literal_refs: 0,
                    view_adapter_bytes: 0,
                    view_adapter_calls: 0,
                    view_numeric_bytes_copied: 0,
                    view_ops: 0,
                },
                proof: CscProofReceiptV1 {
                    ingress_scans: 2,
                    ingress_visible_bytes: 160,
                    membership_checks: 228,
                    membership_comparisons: 348,
                    unique_roots: 2,
                },
                native: NativeSpmvReceiptV1 {
                    adopted_buffers: 2,
                    borrowed_csc_bytes: 160,
                    borrowed_rhs_bytes: 32,
                    calls: 2,
                    dense_square_bytes: 0,
                    input_copy_bytes: 0,
                    output_bytes: 48,
                    output_copy_bytes: 0,
                    scratch_heap_peak: 0,
                    terms: 7,
                },
                roots: 7,
                cuts: 21,
                candidates: 288,
                references: 435,
                probes: 167,
                transitions: 48,
                inserts: 10,
                bindings: &[
                    Binding {
                        name: "A",
                        owner: "A",
                        shape: [3, 2],
                        backing: 72,
                        words: &[0x3fe0000000000000, 0x3ff0000000000000, 0xbfe0000000000000],
                        sparse: Some((&[0, 2, 3], &[0, 2, 1])),
                    },
                    Binding {
                        name: "B",
                        owner: "B",
                        shape: [3, 2],
                        backing: 88,
                        words: &[
                            0xbff0000000000000,
                            0x3fd0000000000000,
                            0x3fe0000000000000,
                            0xbfe0000000000000,
                        ],
                        sparse: Some((&[0, 2, 4], &[0, 1, 1, 2])),
                    },
                    Binding {
                        name: "H",
                        owner: "H",
                        shape: [1, 3],
                        backing: 24,
                        words: &[0x3ff0000000000000, 0x0000000000000000, 0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "M",
                        owner: "B",
                        shape: [3, 2],
                        backing: 88,
                        words: &[
                            0xbff0000000000000,
                            0x3fd0000000000000,
                            0x3fe0000000000000,
                            0xbfe0000000000000,
                        ],
                        sparse: Some((&[0, 2, 4], &[0, 1, 1, 2])),
                    },
                    Binding {
                        name: "N",
                        owner: "N",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x4000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Out",
                        owner: "Y_generated",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0xc000000000000000, 0xbff8000000000000, 0x4000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "P",
                        owner: "P_generated",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x3ff0000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "SavedY",
                        owner: "Y_ingress",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0xbff0000000000000, 0x0000000000000000, 0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "X",
                        owner: "X",
                        shape: [2, 1],
                        backing: 16,
                        words: &[0x4000000000000000, 0xc010000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Y",
                        owner: "Y_generated",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0xc000000000000000, 0xbff8000000000000, 0x4000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Z",
                        owner: "Z",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x0000000000000000],
                        sparse: None,
                    },
                ],
            },
            Case {
                label: "base-5",
                n: 5,
                quote: MixedJobQuoteV1 {
                    ingress_bytes: 240,
                    backing_bytes: 432,
                    admission_work: 240142,
                    execution_work: 306825,
                    total_work: 546967,
                    payload_bytes: 33768,
                    response_bytes: 0,
                },
                progress: MixedProgressV1 {
                    kernels: 10,
                    regions: 17,
                    started: 5,
                    returned: 5,
                    latches: 5,
                    predicates: 5,
                    peak: 296,
                    final_live: 272,
                    edge_pairs: 356,
                    edges: 43,
                    max_depth: 1,
                    frame_copy_bytes: 0,
                    return_copy_bytes: 0,
                },
                storage: MixedStorageV1 {
                    cow_copied_bytes: 0,
                    cow_detaches: 0,
                    cow_written_bytes: 0,
                    created_dense_buffers: 10,
                    created_dense_capacity: 160,
                    gemm_adopted_buffers: 5,
                    gemm_borrowed_bytes: 240,
                    gemm_calls: 5,
                    gemm_coeff_sum: 60,
                    gemm_input_copy_bytes: 0,
                    gemm_output_bytes: 40,
                    gemm_scratch_heap_peak: 0,
                    gemm_work: 65,
                    plan_literal_capacity: 0,
                    plan_literal_refs: 0,
                    view_adapter_bytes: 0,
                    view_adapter_calls: 0,
                    view_numeric_bytes_copied: 0,
                    view_ops: 0,
                },
                proof: CscProofReceiptV1 {
                    ingress_scans: 2,
                    ingress_visible_bytes: 160,
                    membership_checks: 492,
                    membership_comparisons: 731,
                    unique_roots: 2,
                },
                native: NativeSpmvReceiptV1 {
                    adopted_buffers: 5,
                    borrowed_csc_bytes: 392,
                    borrowed_rhs_bytes: 80,
                    calls: 5,
                    dense_square_bytes: 0,
                    input_copy_bytes: 0,
                    output_bytes: 120,
                    output_copy_bytes: 0,
                    scratch_heap_peak: 0,
                    terms: 17,
                },
                roots: 7,
                cuts: 45,
                candidates: 621,
                references: 936,
                probes: 353,
                transitions: 105,
                inserts: 19,
                bindings: &[
                    Binding {
                        name: "A",
                        owner: "A",
                        shape: [3, 2],
                        backing: 72,
                        words: &[0x3fe0000000000000, 0x3ff0000000000000, 0xbfe0000000000000],
                        sparse: Some((&[0, 2, 3], &[0, 2, 1])),
                    },
                    Binding {
                        name: "B",
                        owner: "B",
                        shape: [3, 2],
                        backing: 88,
                        words: &[
                            0xbff0000000000000,
                            0x3fd0000000000000,
                            0x3fe0000000000000,
                            0xbfe0000000000000,
                        ],
                        sparse: Some((&[0, 2, 4], &[0, 1, 1, 2])),
                    },
                    Binding {
                        name: "H",
                        owner: "H",
                        shape: [1, 3],
                        backing: 24,
                        words: &[0x3ff0000000000000, 0x0000000000000000, 0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "M",
                        owner: "A",
                        shape: [3, 2],
                        backing: 72,
                        words: &[0x3fe0000000000000, 0x3ff0000000000000, 0xbfe0000000000000],
                        sparse: Some((&[0, 2, 3], &[0, 2, 1])),
                    },
                    Binding {
                        name: "N",
                        owner: "N",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x4014000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Out",
                        owner: "Y_generated",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0x3ff0000000000000, 0x4000000000000000, 0x4000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "P",
                        owner: "P_generated",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0xc000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "SavedY",
                        owner: "Y_ingress",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0xbff0000000000000, 0x0000000000000000, 0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "X",
                        owner: "X",
                        shape: [2, 1],
                        backing: 16,
                        words: &[0x4000000000000000, 0xc010000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Y",
                        owner: "Y_generated",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0x3ff0000000000000, 0x4000000000000000, 0x4000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Z",
                        owner: "Z",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x0000000000000000],
                        sparse: None,
                    },
                ],
            },
            Case {
                label: "base-6",
                n: 6,
                quote: MixedJobQuoteV1 {
                    ingress_bytes: 240,
                    backing_bytes: 432,
                    admission_work: 240142,
                    execution_work: 306825,
                    total_work: 546967,
                    payload_bytes: 33768,
                    response_bytes: 0,
                },
                progress: MixedProgressV1 {
                    kernels: 12,
                    regions: 20,
                    started: 6,
                    returned: 6,
                    latches: 6,
                    predicates: 6,
                    peak: 296,
                    final_live: 272,
                    edge_pairs: 421,
                    edges: 51,
                    max_depth: 1,
                    frame_copy_bytes: 0,
                    return_copy_bytes: 0,
                },
                storage: MixedStorageV1 {
                    cow_copied_bytes: 0,
                    cow_detaches: 0,
                    cow_written_bytes: 0,
                    created_dense_buffers: 12,
                    created_dense_capacity: 192,
                    gemm_adopted_buffers: 6,
                    gemm_borrowed_bytes: 288,
                    gemm_calls: 6,
                    gemm_coeff_sum: 72,
                    gemm_input_copy_bytes: 0,
                    gemm_output_bytes: 48,
                    gemm_scratch_heap_peak: 0,
                    gemm_work: 78,
                    plan_literal_capacity: 0,
                    plan_literal_refs: 0,
                    view_adapter_bytes: 0,
                    view_adapter_calls: 0,
                    view_numeric_bytes_copied: 0,
                    view_ops: 0,
                },
                proof: CscProofReceiptV1 {
                    ingress_scans: 2,
                    ingress_visible_bytes: 160,
                    membership_checks: 580,
                    membership_comparisons: 876,
                    unique_roots: 2,
                },
                native: NativeSpmvReceiptV1 {
                    adopted_buffers: 6,
                    borrowed_csc_bytes: 480,
                    borrowed_rhs_bytes: 96,
                    calls: 6,
                    dense_square_bytes: 0,
                    input_copy_bytes: 0,
                    output_bytes: 144,
                    output_copy_bytes: 0,
                    scratch_heap_peak: 0,
                    terms: 21,
                },
                roots: 7,
                cuts: 53,
                candidates: 732,
                references: 1103,
                probes: 415,
                transitions: 124,
                inserts: 22,
                bindings: &[
                    Binding {
                        name: "A",
                        owner: "A",
                        shape: [3, 2],
                        backing: 72,
                        words: &[0x3fe0000000000000, 0x3ff0000000000000, 0xbfe0000000000000],
                        sparse: Some((&[0, 2, 3], &[0, 2, 1])),
                    },
                    Binding {
                        name: "B",
                        owner: "B",
                        shape: [3, 2],
                        backing: 88,
                        words: &[
                            0xbff0000000000000,
                            0x3fd0000000000000,
                            0x3fe0000000000000,
                            0xbfe0000000000000,
                        ],
                        sparse: Some((&[0, 2, 4], &[0, 1, 1, 2])),
                    },
                    Binding {
                        name: "H",
                        owner: "H",
                        shape: [1, 3],
                        backing: 24,
                        words: &[0x3ff0000000000000, 0x0000000000000000, 0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "M",
                        owner: "B",
                        shape: [3, 2],
                        backing: 88,
                        words: &[
                            0xbff0000000000000,
                            0x3fd0000000000000,
                            0x3fe0000000000000,
                            0xbfe0000000000000,
                        ],
                        sparse: Some((&[0, 2, 4], &[0, 1, 1, 2])),
                    },
                    Binding {
                        name: "N",
                        owner: "N",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x4018000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Out",
                        owner: "Y_generated",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0xc000000000000000, 0xbff8000000000000, 0x4000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "P",
                        owner: "P_generated",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x3ff0000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "SavedY",
                        owner: "Y_ingress",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0xbff0000000000000, 0x0000000000000000, 0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "X",
                        owner: "X",
                        shape: [2, 1],
                        backing: 16,
                        words: &[0x4000000000000000, 0xc010000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Y",
                        owner: "Y_generated",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0xc000000000000000, 0xbff8000000000000, 0x4000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Z",
                        owner: "Z",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x0000000000000000],
                        sparse: None,
                    },
                ],
            },
            Case {
                label: "empty-A",
                n: 3,
                quote: MixedJobQuoteV1 {
                    ingress_bytes: 192,
                    backing_bytes: 384,
                    admission_work: 240142,
                    execution_work: 306825,
                    total_work: 546967,
                    payload_bytes: 33720,
                    response_bytes: 0,
                },
                progress: MixedProgressV1 {
                    kernels: 6,
                    regions: 11,
                    started: 3,
                    returned: 3,
                    latches: 3,
                    predicates: 3,
                    peak: 248,
                    final_live: 224,
                    edge_pairs: 226,
                    edges: 27,
                    max_depth: 1,
                    frame_copy_bytes: 0,
                    return_copy_bytes: 0,
                },
                storage: MixedStorageV1 {
                    cow_copied_bytes: 0,
                    cow_detaches: 0,
                    cow_written_bytes: 0,
                    created_dense_buffers: 6,
                    created_dense_capacity: 96,
                    gemm_adopted_buffers: 3,
                    gemm_borrowed_bytes: 144,
                    gemm_calls: 3,
                    gemm_coeff_sum: 36,
                    gemm_input_copy_bytes: 0,
                    gemm_output_bytes: 24,
                    gemm_scratch_heap_peak: 0,
                    gemm_work: 39,
                    plan_literal_capacity: 0,
                    plan_literal_refs: 0,
                    view_adapter_bytes: 0,
                    view_adapter_calls: 0,
                    view_numeric_bytes_copied: 0,
                    view_ops: 0,
                },
                proof: CscProofReceiptV1 {
                    ingress_scans: 2,
                    ingress_visible_bytes: 112,
                    membership_checks: 316,
                    membership_comparisons: 467,
                    unique_roots: 2,
                },
                native: NativeSpmvReceiptV1 {
                    adopted_buffers: 3,
                    borrowed_csc_bytes: 136,
                    borrowed_rhs_bytes: 48,
                    calls: 3,
                    dense_square_bytes: 0,
                    input_copy_bytes: 0,
                    output_bytes: 72,
                    output_copy_bytes: 0,
                    scratch_heap_peak: 0,
                    terms: 4,
                },
                roots: 7,
                cuts: 29,
                candidates: 399,
                references: 602,
                probes: 229,
                transitions: 67,
                inserts: 13,
                bindings: &[
                    Binding {
                        name: "A",
                        owner: "A",
                        shape: [3, 2],
                        backing: 24,
                        words: &[],
                        sparse: Some((&[0, 0, 0], &[])),
                    },
                    Binding {
                        name: "B",
                        owner: "B",
                        shape: [3, 2],
                        backing: 88,
                        words: &[
                            0xbff0000000000000,
                            0x3fd0000000000000,
                            0x3fe0000000000000,
                            0xbfe0000000000000,
                        ],
                        sparse: Some((&[0, 2, 4], &[0, 1, 1, 2])),
                    },
                    Binding {
                        name: "H",
                        owner: "H",
                        shape: [1, 3],
                        backing: 24,
                        words: &[0x3ff0000000000000, 0x0000000000000000, 0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "M",
                        owner: "A",
                        shape: [3, 2],
                        backing: 24,
                        words: &[],
                        sparse: Some((&[0, 0, 0], &[])),
                    },
                    Binding {
                        name: "N",
                        owner: "N",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x4008000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Out",
                        owner: "Y_generated",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0x0000000000000000, 0x0000000000000000, 0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "P",
                        owner: "P_generated",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0xc000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "SavedY",
                        owner: "Y_ingress",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0xbff0000000000000, 0x0000000000000000, 0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "X",
                        owner: "X",
                        shape: [2, 1],
                        backing: 16,
                        words: &[0x4000000000000000, 0xc010000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Y",
                        owner: "Y_generated",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0x0000000000000000, 0x0000000000000000, 0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Z",
                        owner: "Z",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x0000000000000000],
                        sparse: None,
                    },
                ],
            },
            Case {
                label: "same-owner-AB",
                n: 3,
                quote: MixedJobQuoteV1 {
                    ingress_bytes: 152,
                    backing_bytes: 344,
                    admission_work: 240142,
                    execution_work: 306825,
                    total_work: 546967,
                    payload_bytes: 33680,
                    response_bytes: 0,
                },
                progress: MixedProgressV1 {
                    kernels: 6,
                    regions: 11,
                    started: 3,
                    returned: 3,
                    latches: 3,
                    predicates: 3,
                    peak: 208,
                    final_live: 184,
                    edge_pairs: 226,
                    edges: 27,
                    max_depth: 1,
                    frame_copy_bytes: 0,
                    return_copy_bytes: 0,
                },
                storage: MixedStorageV1 {
                    cow_copied_bytes: 0,
                    cow_detaches: 0,
                    cow_written_bytes: 0,
                    created_dense_buffers: 6,
                    created_dense_capacity: 96,
                    gemm_adopted_buffers: 3,
                    gemm_borrowed_bytes: 144,
                    gemm_calls: 3,
                    gemm_coeff_sum: 36,
                    gemm_input_copy_bytes: 0,
                    gemm_output_bytes: 24,
                    gemm_scratch_heap_peak: 0,
                    gemm_work: 39,
                    plan_literal_capacity: 0,
                    plan_literal_refs: 0,
                    view_adapter_bytes: 0,
                    view_adapter_calls: 0,
                    view_numeric_bytes_copied: 0,
                    view_ops: 0,
                },
                proof: CscProofReceiptV1 {
                    ingress_scans: 2,
                    ingress_visible_bytes: 144,
                    membership_checks: 287,
                    membership_comparisons: 287,
                    unique_roots: 1,
                },
                native: NativeSpmvReceiptV1 {
                    adopted_buffers: 3,
                    borrowed_csc_bytes: 216,
                    borrowed_rhs_bytes: 48,
                    calls: 3,
                    dense_square_bytes: 0,
                    input_copy_bytes: 0,
                    output_bytes: 72,
                    output_copy_bytes: 0,
                    scratch_heap_peak: 0,
                    terms: 9,
                },
                roots: 6,
                cuts: 29,
                candidates: 399,
                references: 573,
                probes: 229,
                transitions: 67,
                inserts: 13,
                bindings: &[
                    Binding {
                        name: "A",
                        owner: "A",
                        shape: [3, 2],
                        backing: 72,
                        words: &[0x3fe0000000000000, 0x3ff0000000000000, 0xbfe0000000000000],
                        sparse: Some((&[0, 2, 3], &[0, 2, 1])),
                    },
                    Binding {
                        name: "B",
                        owner: "A",
                        shape: [3, 2],
                        backing: 72,
                        words: &[0x3fe0000000000000, 0x3ff0000000000000, 0xbfe0000000000000],
                        sparse: Some((&[0, 2, 3], &[0, 2, 1])),
                    },
                    Binding {
                        name: "H",
                        owner: "H",
                        shape: [1, 3],
                        backing: 24,
                        words: &[0x3ff0000000000000, 0x0000000000000000, 0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "M",
                        owner: "A",
                        shape: [3, 2],
                        backing: 72,
                        words: &[0x3fe0000000000000, 0x3ff0000000000000, 0xbfe0000000000000],
                        sparse: Some((&[0, 2, 3], &[0, 2, 1])),
                    },
                    Binding {
                        name: "N",
                        owner: "N",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x4008000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Out",
                        owner: "Y_generated",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0x3ff0000000000000, 0x4000000000000000, 0x4000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "P",
                        owner: "P_generated",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x3ff0000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "SavedY",
                        owner: "Y_ingress",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0xbff0000000000000, 0x0000000000000000, 0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "X",
                        owner: "X",
                        shape: [2, 1],
                        backing: 16,
                        words: &[0x4000000000000000, 0xc010000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Y",
                        owner: "Y_generated",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0x3ff0000000000000, 0x4000000000000000, 0x4000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Z",
                        owner: "Z",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x0000000000000000],
                        sparse: None,
                    },
                ],
            },
            Case {
                label: "equal-content-distinct-AB",
                n: 3,
                quote: MixedJobQuoteV1 {
                    ingress_bytes: 224,
                    backing_bytes: 416,
                    admission_work: 240142,
                    execution_work: 306825,
                    total_work: 546967,
                    payload_bytes: 33752,
                    response_bytes: 0,
                },
                progress: MixedProgressV1 {
                    kernels: 6,
                    regions: 11,
                    started: 3,
                    returned: 3,
                    latches: 3,
                    predicates: 3,
                    peak: 280,
                    final_live: 256,
                    edge_pairs: 226,
                    edges: 27,
                    max_depth: 1,
                    frame_copy_bytes: 0,
                    return_copy_bytes: 0,
                },
                storage: MixedStorageV1 {
                    cow_copied_bytes: 0,
                    cow_detaches: 0,
                    cow_written_bytes: 0,
                    created_dense_buffers: 6,
                    created_dense_capacity: 96,
                    gemm_adopted_buffers: 3,
                    gemm_borrowed_bytes: 144,
                    gemm_calls: 3,
                    gemm_coeff_sum: 36,
                    gemm_input_copy_bytes: 0,
                    gemm_output_bytes: 24,
                    gemm_scratch_heap_peak: 0,
                    gemm_work: 39,
                    plan_literal_capacity: 0,
                    plan_literal_refs: 0,
                    view_adapter_bytes: 0,
                    view_adapter_calls: 0,
                    view_numeric_bytes_copied: 0,
                    view_ops: 0,
                },
                proof: CscProofReceiptV1 {
                    ingress_scans: 2,
                    ingress_visible_bytes: 144,
                    membership_checks: 316,
                    membership_comparisons: 495,
                    unique_roots: 2,
                },
                native: NativeSpmvReceiptV1 {
                    adopted_buffers: 3,
                    borrowed_csc_bytes: 216,
                    borrowed_rhs_bytes: 48,
                    calls: 3,
                    dense_square_bytes: 0,
                    input_copy_bytes: 0,
                    output_bytes: 72,
                    output_copy_bytes: 0,
                    scratch_heap_peak: 0,
                    terms: 9,
                },
                roots: 7,
                cuts: 29,
                candidates: 399,
                references: 602,
                probes: 229,
                transitions: 67,
                inserts: 13,
                bindings: &[
                    Binding {
                        name: "A",
                        owner: "A",
                        shape: [3, 2],
                        backing: 72,
                        words: &[0x3fe0000000000000, 0x3ff0000000000000, 0xbfe0000000000000],
                        sparse: Some((&[0, 2, 3], &[0, 2, 1])),
                    },
                    Binding {
                        name: "B",
                        owner: "B",
                        shape: [3, 2],
                        backing: 72,
                        words: &[0x3fe0000000000000, 0x3ff0000000000000, 0xbfe0000000000000],
                        sparse: Some((&[0, 2, 3], &[0, 2, 1])),
                    },
                    Binding {
                        name: "H",
                        owner: "H",
                        shape: [1, 3],
                        backing: 24,
                        words: &[0x3ff0000000000000, 0x0000000000000000, 0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "M",
                        owner: "B",
                        shape: [3, 2],
                        backing: 72,
                        words: &[0x3fe0000000000000, 0x3ff0000000000000, 0xbfe0000000000000],
                        sparse: Some((&[0, 2, 3], &[0, 2, 1])),
                    },
                    Binding {
                        name: "N",
                        owner: "N",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x4008000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Out",
                        owner: "Y_generated",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0x3ff0000000000000, 0x4000000000000000, 0x4000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "P",
                        owner: "P_generated",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x3ff0000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "SavedY",
                        owner: "Y_ingress",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0xbff0000000000000, 0x0000000000000000, 0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "X",
                        owner: "X",
                        shape: [2, 1],
                        backing: 16,
                        words: &[0x4000000000000000, 0xc010000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Y",
                        owner: "Y_generated",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0x3ff0000000000000, 0x4000000000000000, 0x4000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Z",
                        owner: "Z",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x0000000000000000],
                        sparse: None,
                    },
                ],
            },
            Case {
                label: "legacy-reserve-A-N1",
                n: 1,
                quote: MixedJobQuoteV1 {
                    ingress_bytes: 256,
                    backing_bytes: 448,
                    admission_work: 240142,
                    execution_work: 306825,
                    total_work: 546967,
                    payload_bytes: 33784,
                    response_bytes: 0,
                },
                progress: MixedProgressV1 {
                    kernels: 2,
                    regions: 5,
                    started: 1,
                    returned: 1,
                    latches: 1,
                    predicates: 1,
                    peak: 288,
                    final_live: 288,
                    edge_pairs: 96,
                    edges: 11,
                    max_depth: 1,
                    frame_copy_bytes: 0,
                    return_copy_bytes: 0,
                },
                storage: MixedStorageV1 {
                    cow_copied_bytes: 0,
                    cow_detaches: 0,
                    cow_written_bytes: 0,
                    created_dense_buffers: 2,
                    created_dense_capacity: 32,
                    gemm_adopted_buffers: 1,
                    gemm_borrowed_bytes: 48,
                    gemm_calls: 1,
                    gemm_coeff_sum: 12,
                    gemm_input_copy_bytes: 0,
                    gemm_output_bytes: 8,
                    gemm_scratch_heap_peak: 0,
                    gemm_work: 13,
                    plan_literal_capacity: 0,
                    plan_literal_refs: 0,
                    view_adapter_bytes: 0,
                    view_adapter_calls: 0,
                    view_numeric_bytes_copied: 0,
                    view_ops: 0,
                },
                proof: CscProofReceiptV1 {
                    ingress_scans: 2,
                    ingress_visible_bytes: 160,
                    membership_checks: 140,
                    membership_comparisons: 203,
                    unique_roots: 2,
                },
                native: NativeSpmvReceiptV1 {
                    adopted_buffers: 1,
                    borrowed_csc_bytes: 72,
                    borrowed_rhs_bytes: 16,
                    calls: 1,
                    dense_square_bytes: 0,
                    input_copy_bytes: 0,
                    output_bytes: 24,
                    output_copy_bytes: 0,
                    scratch_heap_peak: 0,
                    terms: 3,
                },
                roots: 7,
                cuts: 13,
                candidates: 177,
                references: 268,
                probes: 105,
                transitions: 29,
                inserts: 7,
                bindings: &[
                    Binding {
                        name: "A",
                        owner: "A",
                        shape: [3, 2],
                        backing: 88,
                        words: &[0x3fe0000000000000, 0x3ff0000000000000, 0xbfe0000000000000],
                        sparse: Some((&[0, 2, 3], &[0, 2, 1])),
                    },
                    Binding {
                        name: "B",
                        owner: "B",
                        shape: [3, 2],
                        backing: 88,
                        words: &[
                            0xbff0000000000000,
                            0x3fd0000000000000,
                            0x3fe0000000000000,
                            0xbfe0000000000000,
                        ],
                        sparse: Some((&[0, 2, 4], &[0, 1, 1, 2])),
                    },
                    Binding {
                        name: "H",
                        owner: "H",
                        shape: [1, 3],
                        backing: 24,
                        words: &[0x3ff0000000000000, 0x0000000000000000, 0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "M",
                        owner: "A",
                        shape: [3, 2],
                        backing: 88,
                        words: &[0x3fe0000000000000, 0x3ff0000000000000, 0xbfe0000000000000],
                        sparse: Some((&[0, 2, 3], &[0, 2, 1])),
                    },
                    Binding {
                        name: "N",
                        owner: "N",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x3ff0000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Out",
                        owner: "Y_generated",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0x3ff0000000000000, 0x4000000000000000, 0x4000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "P",
                        owner: "P_generated",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0xbff0000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "SavedY",
                        owner: "Y_ingress",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0xbff0000000000000, 0x0000000000000000, 0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "X",
                        owner: "X",
                        shape: [2, 1],
                        backing: 16,
                        words: &[0x4000000000000000, 0xc010000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Y",
                        owner: "Y_generated",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0x3ff0000000000000, 0x4000000000000000, 0x4000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Z",
                        owner: "Z",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x0000000000000000],
                        sparse: None,
                    },
                ],
            },
            Case {
                label: "legacy-reserve-A-N2",
                n: 2,
                quote: MixedJobQuoteV1 {
                    ingress_bytes: 256,
                    backing_bytes: 448,
                    admission_work: 240142,
                    execution_work: 306825,
                    total_work: 546967,
                    payload_bytes: 33784,
                    response_bytes: 0,
                },
                progress: MixedProgressV1 {
                    kernels: 4,
                    regions: 8,
                    started: 2,
                    returned: 2,
                    latches: 2,
                    predicates: 2,
                    peak: 312,
                    final_live: 288,
                    edge_pairs: 161,
                    edges: 19,
                    max_depth: 1,
                    frame_copy_bytes: 0,
                    return_copy_bytes: 0,
                },
                storage: MixedStorageV1 {
                    cow_copied_bytes: 0,
                    cow_detaches: 0,
                    cow_written_bytes: 0,
                    created_dense_buffers: 4,
                    created_dense_capacity: 64,
                    gemm_adopted_buffers: 2,
                    gemm_borrowed_bytes: 96,
                    gemm_calls: 2,
                    gemm_coeff_sum: 24,
                    gemm_input_copy_bytes: 0,
                    gemm_output_bytes: 16,
                    gemm_scratch_heap_peak: 0,
                    gemm_work: 26,
                    plan_literal_capacity: 0,
                    plan_literal_refs: 0,
                    view_adapter_bytes: 0,
                    view_adapter_calls: 0,
                    view_numeric_bytes_copied: 0,
                    view_ops: 0,
                },
                proof: CscProofReceiptV1 {
                    ingress_scans: 2,
                    ingress_visible_bytes: 160,
                    membership_checks: 228,
                    membership_comparisons: 348,
                    unique_roots: 2,
                },
                native: NativeSpmvReceiptV1 {
                    adopted_buffers: 2,
                    borrowed_csc_bytes: 160,
                    borrowed_rhs_bytes: 32,
                    calls: 2,
                    dense_square_bytes: 0,
                    input_copy_bytes: 0,
                    output_bytes: 48,
                    output_copy_bytes: 0,
                    scratch_heap_peak: 0,
                    terms: 7,
                },
                roots: 7,
                cuts: 21,
                candidates: 288,
                references: 435,
                probes: 167,
                transitions: 48,
                inserts: 10,
                bindings: &[
                    Binding {
                        name: "A",
                        owner: "A",
                        shape: [3, 2],
                        backing: 88,
                        words: &[0x3fe0000000000000, 0x3ff0000000000000, 0xbfe0000000000000],
                        sparse: Some((&[0, 2, 3], &[0, 2, 1])),
                    },
                    Binding {
                        name: "B",
                        owner: "B",
                        shape: [3, 2],
                        backing: 88,
                        words: &[
                            0xbff0000000000000,
                            0x3fd0000000000000,
                            0x3fe0000000000000,
                            0xbfe0000000000000,
                        ],
                        sparse: Some((&[0, 2, 4], &[0, 1, 1, 2])),
                    },
                    Binding {
                        name: "H",
                        owner: "H",
                        shape: [1, 3],
                        backing: 24,
                        words: &[0x3ff0000000000000, 0x0000000000000000, 0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "M",
                        owner: "B",
                        shape: [3, 2],
                        backing: 88,
                        words: &[
                            0xbff0000000000000,
                            0x3fd0000000000000,
                            0x3fe0000000000000,
                            0xbfe0000000000000,
                        ],
                        sparse: Some((&[0, 2, 4], &[0, 1, 1, 2])),
                    },
                    Binding {
                        name: "N",
                        owner: "N",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x4000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Out",
                        owner: "Y_generated",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0xc000000000000000, 0xbff8000000000000, 0x4000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "P",
                        owner: "P_generated",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x3ff0000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "SavedY",
                        owner: "Y_ingress",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0xbff0000000000000, 0x0000000000000000, 0x0000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "X",
                        owner: "X",
                        shape: [2, 1],
                        backing: 16,
                        words: &[0x4000000000000000, 0xc010000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Y",
                        owner: "Y_generated",
                        shape: [3, 1],
                        backing: 24,
                        words: &[0xc000000000000000, 0xbff8000000000000, 0x4000000000000000],
                        sparse: None,
                    },
                    Binding {
                        name: "Z",
                        owner: "Z",
                        shape: [1, 1],
                        backing: 8,
                        words: &[0x0000000000000000],
                        sparse: None,
                    },
                ],
            },
        ];

        fn find_case(label: &str) -> &Case {
            CASES.iter().find(|c| c.label == label).unwrap()
        }
        fn assert_preflight(e: MixedDiagnosticV1, code: &str, phase: MixedPhaseV1, scans: u64) {
            assert_eq!(
                (e.code, e.stage, e.phase, e.start, e.end, e.kernels_started),
                (code, MixedStageV1::Run, Some(phase), 0, 0, 0)
            );
            assert_eq!(take_csc_validate_calls(), scans);
            assert_eq!(runtime::take_sink_observations().driver_calls, 0);
            no_vm();
        }
        #[test]
        fn a02_02_csc_runtime_preflight_and_late_native_overflow_recovery() {
            let p = compile("R=spmv(U,V);", 6, &specs()).unwrap();
            let c = find_case("base-2");
            let v = inputs(csc_a(), csc_b(), 2.);
            let good = limits(c.quote);
            let cancel = AtomicBool::new(false);
            let saved = p.execute(&v, good, &cancel).unwrap();
            for (l, code, phase, scans) in [
                (
                    JobLimits {
                        work: 240141,
                        ..good
                    },
                    "C7_ADMISSION_WORK_LIMIT",
                    MixedPhaseV1::Entry,
                    0,
                ),
                (
                    JobLimits {
                        resident_bytes: 431,
                        ..good
                    },
                    "C7_BACKING_LIMIT",
                    MixedPhaseV1::AfterCount,
                    2,
                ),
                (
                    JobLimits {
                        work: 546966,
                        ..good
                    },
                    "C7_WORK_LIMIT",
                    MixedPhaseV1::AfterCount,
                    2,
                ),
                (
                    JobLimits {
                        payload_bytes: 33767,
                        ..good
                    },
                    "C7_PAYLOAD_LIMIT",
                    MixedPhaseV1::AfterCount,
                    2,
                ),
            ] {
                reset_all();
                assert_preflight(p.execute(&v, l, &cancel).unwrap_err(), code, phase, scans);
            }
            reset_all();
            assert_preflight(
                p.execute(&v, good, &AtomicBool::new(true)).unwrap_err(),
                "R_CANCELLED",
                MixedPhaseV1::Entry,
                0,
            );
            for count in [7., 2.5, -1.] {
                let bad = inputs(csc_a(), csc_b(), count);
                reset_all();
                assert_preflight(
                    p.execute(&bad, good, &cancel).unwrap_err(),
                    "C6_COUNT",
                    MixedPhaseV1::BeforeCount,
                    2,
                );
            }
            for (b, completed_terms) in [
                (
                    Handle::csc_canonical(
                        [3, 2],
                        vec![0, 2, 4],
                        vec![0, 1, 1, 2],
                        le(&[f64::MAX, 0.25, 0.5, -0.5]),
                    )
                    .unwrap(),
                    3,
                ),
                (
                    Handle::csc_canonical(
                        [3, 2],
                        vec![0, 1, 2],
                        vec![0, 0],
                        le(&[f64::MAX / 2., -f64::MAX / 4.]),
                    )
                    .unwrap(),
                    4,
                ),
            ] {
                // Cold dangerous B is structurally admitted, but not applied at N1.
                let cold = inputs(csc_a(), b.clone(), 1.);
                reset_all();
                let one = p.execute(&cold, good, &cancel).unwrap();
                assert_eq!(one.get("Out").unwrap().as_f64().unwrap(), [1., 2., 2.]);
                assert_eq!(take_csc_validate_calls(), 2);
                let bad = inputs(csc_a(), b.clone(), 2.);
                let words = raw(&b);
                reset_all();
                let e = p.execute(&bad, good, &cancel).unwrap_err();
                assert_eq!(
                    (
                        e.code,
                        e.stage,
                        e.phase,
                        e.start,
                        e.end,
                        e.block,
                        e.instruction
                    ),
                    (
                        "R_A02_SPMV_OVERFLOW",
                        MixedStageV1::Run,
                        Some(MixedPhaseV1::KernelBefore),
                        54,
                        63,
                        Some((1, 0)),
                        Some(2)
                    )
                );
                assert_eq!(
                    e.location,
                    Some(MixedSourceLocationV1::Raw {
                        fragment: 5,
                        local_start: 2,
                        local_end: 11
                    })
                );
                assert_eq!(
                    (
                        e.iteration,
                        e.frame_call_id,
                        e.frame_depth,
                        e.occurrence,
                        e.entry_prefix,
                        e.kernels_started
                    ),
                    (2, 2, 1, Some(2), 3, 4)
                );
                assert_eq!(
                    (
                        e.calls_started,
                        e.calls_completed,
                        e.latches,
                        e.regions,
                        e.predicates
                    ),
                    (2, 1, 1, 6, 2)
                );
                let o = csc_proof::observer::take();
                assert_eq!(
                    (
                        o.native_attempts,
                        o.native_traversals,
                        o.native_terms,
                        o.native_completions
                    ),
                    (2, 2, completed_terms, 1)
                );
                assert_eq!(take_csc_validate_calls(), 2);
                assert_eq!(raw(&b), words);
                assert_eq!(one.get("Out").unwrap().as_f64().unwrap(), [1., 2., 2.]);
                assert_result(&saved, &v, c);
                let recovered = p.execute(&v, good, &cancel).unwrap();
                assert_result(&recovered, &v, c);
                assert!(
                    !recovered
                        .get("Out")
                        .unwrap()
                        .same_handle(saved.get("Out").unwrap())
                );
            }
        }
        #[test]
        fn a02_02_csc_recording_alias_class_and_actual_cancel_prefixes() {
            let p = compile("R=spmv(U,V);", 6, &specs()).unwrap();
            let c = find_case("base-2");
            let v = inputs(csc_a(), csc_b(), 2.);
            let good = limits(c.quote);
            let mut cut_shapes = Vec::new();
            reset_all();
            let (attempt, trace) = runtime::run_csc_priced_recorded(
                &p.0,
                &v,
                good,
                &mut |_| false,
                &mut |header, refs| {
                    let mut sparse = vec![];
                    for (i, r) in refs.iter().enumerate() {
                        if matches!(r.value.as_ref(), Value::SparseCsc(_)) {
                            assert!(
                                Arc::ptr_eq(r.value, &v[0].1.0) || Arc::ptr_eq(r.value, &v[1].1.0)
                            );
                            sparse.push(i);
                        }
                    }
                    cut_shapes.push((header.first as usize, sparse));
                },
            );
            assert!(attempt.result.is_ok());
            assert_eq!(attempt.csc_receipts, Some((c.proof, c.native)));
            assert_eq!(
                (trace.rows.len(), trace.cuts.len(), trace.aliases.len()),
                (
                    c.probes + c.transitions,
                    c.cuts as usize,
                    c.references as usize
                )
            );
            for (start, refs) in cut_shapes {
                for i in refs {
                    let row = &trace.aliases[start + i];
                    assert_eq!(row.handle_class, row.backing_class);
                    assert_eq!((row.rows, row.cols, row.offset_bytes), (3, 2, 0));
                }
            }
            assert_eq!(take_csc_validate_calls(), 2);
            for (phase, prefix) in [
                (ProbePhase::KernelBefore, 3),
                (ProbePhase::KernelAfter, 4),
                (ProbePhase::BeforeReturn, 4),
                (ProbePhase::BeforeCommit, 4),
            ] {
                reset_all();
                let a = runtime::run_csc_priced(&p.0, &v, good, &mut |q| {
                    q.phase == phase
                        && (phase == ProbePhase::BeforeCommit
                            || q.iteration == 2
                                && (phase == ProbePhase::BeforeReturn
                                    || q.frame_depth == 1 && q.instruction == Some(2)))
                });
                let e = a.result.unwrap_err();
                assert_eq!(
                    (e.code, e.origin.phase, e.kernels_started),
                    ("R_CANCELLED", phase, prefix)
                );
                assert_eq!(a.csc_receipts, None);
                assert_eq!(take_csc_validate_calls(), 2);
                assert_eq!(runtime::take_sink_observations().driver_calls, 1);
                let recovered = p.execute(&v, good, &AtomicBool::new(false)).unwrap();
                assert_result(&recovered, &v, c);
            }
        }
        #[test]
        fn a02_02_csc_contiguous_rhs_view_borrowed_span_and_tight_caps() {
            let parent = dense([2, 2], vec![101., -37., 2., -4.]);
            let view = parent.column(2).unwrap();
            assert!(view.shares_backing(&parent) && !view.same_handle(&parent));
            assert_eq!(view.offset_bytes().unwrap(), 16);
            assert_eq!(view.descriptor().unwrap().backing_bytes, 32);
            assert_eq!(
                view.as_f64().unwrap().as_ptr(),
                parent.as_f64().unwrap()[2..].as_ptr()
            );
            let mut declared = specs();
            declared[3] = MixedCscInputSpecV1::dense("X", [2, 1], 32, true);
            let p = compile("R=spmv(U,V);", 6, &declared).unwrap();
            let cancel = AtomicBool::new(false);
            for label in ["base-0", "base-2", "base-6"] {
                let c = find_case(label);
                let mut v = inputs(csc_a(), csc_b(), c.n as f64);
                v[3].1 = view.clone();
                let q = MixedJobQuoteV1 {
                    ingress_bytes: 256,
                    backing_bytes: 448,
                    payload_bytes: 33784,
                    ..c.quote
                };
                reset_all();
                let r = p.execute(&v, limits(q), &cancel).unwrap();
                assert_eq!(r.receipt.common.quote, q);
                assert_eq!(
                    r.receipt.common.progress,
                    MixedProgressV1 {
                        peak: c.progress.peak + 16,
                        final_live: c.progress.final_live + 16,
                        ..c.progress
                    }
                );
                assert_eq!(r.receipt.common.storage, c.storage);
                assert_eq!(
                    (r.receipt.csc_proof, r.receipt.native_spmv),
                    (c.proof, c.native)
                );
                assert_eq!(take_csc_validate_calls(), 2);
                assert!(r.get("X").unwrap().same_handle(&view));
                for e in c.bindings.iter().filter(|e| e.name != "X") {
                    verify_binding(r.get(e.name).unwrap(), e, label);
                }
                assert_eq!(parent.as_f64().unwrap(), [101., -37., 2., -4.]);
            }
            let mut bad = inputs(csc_a(), csc_b(), 2.);
            bad[3].1 = view.clone();
            let q = p.quote(256).unwrap();
            for (l, code, phase, scans) in [
                (
                    JobLimits {
                        resident_bytes: 447,
                        ..limits(q)
                    },
                    "C7_BACKING_LIMIT",
                    MixedPhaseV1::AfterCount,
                    2,
                ),
                (
                    JobLimits {
                        work: 546966,
                        ..limits(q)
                    },
                    "C7_WORK_LIMIT",
                    MixedPhaseV1::AfterCount,
                    2,
                ),
                (
                    JobLimits {
                        payload_bytes: 33783,
                        ..limits(q)
                    },
                    "C7_PAYLOAD_LIMIT",
                    MixedPhaseV1::AfterCount,
                    2,
                ),
                (
                    JobLimits {
                        work: 240141,
                        ..limits(q)
                    },
                    "C7_ADMISSION_WORK_LIMIT",
                    MixedPhaseV1::Entry,
                    0,
                ),
            ] {
                reset_all();
                assert_preflight(p.execute(&bad, l, &cancel).unwrap_err(), code, phase, scans);
                assert_eq!(
                    p.execute(&bad, limits(q), &cancel)
                        .unwrap()
                        .get("Out")
                        .unwrap()
                        .as_f64()
                        .unwrap(),
                    [-2., -1.5, 2.]
                );
            }
            // Original owned-only and a separately allowed-but-tight view plan.
            for allow in [false, true] {
                declared[3] = MixedCscInputSpecV1::dense("X", [2, 1], 16, allow);
                let tight = compile("R=spmv(U,V);", 6, &declared).unwrap();
                reset_all();
                let e = tight
                    .execute(&bad, JobLimits::default(), &cancel)
                    .unwrap_err();
                // The ingress scan order is caller vector order: A, B then H, X.
                assert_preflight(e, "R_A03B_LAYOUT", MixedPhaseV1::Entry, 2);
                let v = inputs(csc_a(), csc_b(), 2.);
                let c = find_case("base-2");
                let r = tight.execute(&v, limits(c.quote), &cancel).unwrap();
                assert_result(&r, &v, c);
            }
            assert_eq!(parent.as_f64().unwrap(), [101., -37., 2., -4.]);
        }
        #[test]
        fn a02_02_csc_all_dense_explicit_profile_parity() {
            let mut declared = specs();
            declared[0] = MixedCscInputSpecV1::dense("A", [3, 2], 48, false);
            declared[1] = MixedCscInputSpecV1::dense("B", [3, 2], 48, false);
            let old_specs = [
                InputSpec::dense("A", [3, 2], 48, false),
                InputSpec::dense("B", [3, 2], 48, false),
                InputSpec::dense("H", [1, 3], 24, false),
                InputSpec::dense("X", [2, 1], 16, false),
                InputSpec::dense("Y", [3, 1], 24, false),
                InputSpec::dense("Z", [1, 1], 8, false),
                InputSpec::dense("N", [1, 1], 8, false),
            ];
            let mut t = MixedBuilderV1::new();
            let pre = t.numeric("SavedY=Y;M=B;P=Z;").unwrap();
            let sense = t.numeric("P=gemm_f64(H,Y);").unwrap();
            let yes = t.numeric("M=A;").unwrap();
            let no = t.numeric("M=B;").unwrap();
            let post = t.numeric("Out=Y;").unwrap();
            let child = t.numeric("R=gemm_f64(U,V);").unwrap();
            let root = seq([
                pre,
                MixedPieceV1::repeat(
                    "N",
                    6,
                    seq([
                        sense,
                        MixedPieceV1::if_else("P", "Z", seq([yes]), seq([no])).unwrap(),
                        MixedPieceV1::call("step", &["M", "X"], "Y").unwrap(),
                    ]),
                )
                .unwrap(),
                post,
            ]);
            let child = MixedDefinitionV1::new("step", &["U", "V"], "R", seq([child])).unwrap();
            let cancel = AtomicBool::new(false);
            let old = t.compile(root, child, &old_specs, &cancel).unwrap();
            let new = compile("R=gemm_f64(U,V);", 6, &declared).unwrap();
            assert_ne!(old.request_id(), new.request_id());
            assert_ne!(old.identity(), new.identity());
            assert_ne!(old.price_id(), new.price_id());
            let oq = MixedJobQuoteV1 {
                ingress_bytes: 176,
                backing_bytes: 368,
                admission_work: 239253,
                execution_work: 276041,
                total_work: 515294,
                payload_bytes: 29256,
                response_bytes: 0,
            };
            let nq = MixedJobQuoteV1 {
                admission_work: 239745,
                total_work: 515786,
                payload_bytes: 30280,
                ..oq
            };
            assert_eq!((old.quote(176).unwrap(), new.quote(176).unwrap()), (oq, nq));
            for n in [0, 2, 6] {
                let v = inputs(
                    dense([3, 2], vec![0.5, 0., 1., 0., -0.5, 0.]),
                    dense([3, 2], vec![-1., 0.25, 0., 0., 0.5, -0.5]),
                    n as f64,
                );
                let a = old.execute(&v, limits(oq), &cancel).unwrap();
                reset_all();
                let b = new.execute(&v, limits(nq), &cancel).unwrap();
                assert_eq!(b.receipt.csc_proof, CscProofReceiptV1::default());
                assert_eq!(b.receipt.native_spmv, NativeSpmvReceiptV1::default());
                assert_eq!(
                    csc_proof::observer::take(),
                    csc_proof::observer::Counts::default()
                );
                assert_eq!(take_csc_validate_calls(), 0);
                assert_eq!(
                    (a.receipt.progress, a.receipt.storage),
                    (b.receipt.common.progress, b.receipt.common.storage)
                );
                assert_eq!(
                    (
                        a.receipt.census_cuts,
                        a.receipt.census_candidates,
                        a.receipt.census_references,
                        a.receipt.ingress_unique_roots
                    ),
                    (
                        b.receipt.common.census_cuts,
                        b.receipt.common.census_candidates,
                        b.receipt.common.census_references,
                        b.receipt.common.ingress_unique_roots
                    )
                );
                let expected = if n == 0 {
                    [-1., 0., 0.]
                } else {
                    [-2., -1.5, 2.]
                };
                assert_eq!(b.get("Out").unwrap().as_f64().unwrap(), expected);
                let s = b.receipt.common.storage;
                assert_eq!(
                    (
                        s.gemm_calls,
                        s.gemm_work,
                        s.gemm_borrowed_bytes,
                        s.gemm_output_bytes,
                        s.gemm_coeff_sum,
                        s.gemm_adopted_buffers,
                        s.created_dense_buffers,
                        s.created_dense_capacity
                    ),
                    (2 * n, 36 * n, 112 * n, 32 * n, 20 * n, 2 * n, 2 * n, 32 * n)
                );
                for (name, h) in a.bindings() {
                    let got = b.get(name).unwrap();
                    assert_eq!(raw(h), raw(got));
                    assert_eq!(h.descriptor().unwrap(), got.descriptor().unwrap());
                    for (other, refh) in a.bindings() {
                        assert_eq!(h.same_handle(refh), got.same_handle(b.get(other).unwrap()));
                    }
                }
            }
        }
    }
}
