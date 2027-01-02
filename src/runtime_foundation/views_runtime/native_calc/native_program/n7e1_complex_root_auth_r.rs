//! Actual root plane owner proof with equal-byte distinct and resealed counterfeit.
//! Child native_program/structured.rs.
use super::*;
use crate::resource_context_v1::{
    ResourceLimitsV1, ResourceRequestV1,
    ledger_v1::{JobBudgetV1, LedgerSlotsV1, ResourceContextV1, create_resource_context_v1},
};
use std::{
    fs::File,
    io::{Seek, SeekFrom},
    path::PathBuf,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
static NO: AtomicBool = AtomicBool::new(false);
struct Input(PathBuf);
impl Input {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "nv-n7e1-auth-r-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let mut b = b"NVCOMPL1".to_vec();
        b.extend([2, 0, 0, 0, 0, 0, 0, 0]);
        for x in [2u64, 1, 1, 2, 1, 2] {
            b.extend(x.to_le_bytes())
        }
        std::fs::write(&p, b).unwrap();
        Self(p)
    }
    fn load(&self, j: &JobBudgetV1, shape: Shape) -> Arc<Value> {
        let mut f = File::open(&self.0).unwrap();
        f.seek(SeekFrom::Start(32)).unwrap();
        let p = j.import_c64_file_with_header(&mut f, 2, 32, &NO).unwrap();
        assert_ne!(p[0].owner_id(), p[1].owner_id());
        Arc::new(Value::dense(
            Dense::from_proven_tracked_c64(shape, [p[0].share(), p[1].share()]).unwrap(),
        ))
    }
}
impl Drop for Input {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
fn ctx() -> (ResourceContextV1, ResourceLimitsV1) {
    let l = ResourceLimitsV1 {
        resident_bytes: 64,
        work_credits: 24,
        payload_bytes: 64,
        disk_bytes: 0,
        workers: 1,
    };
    (
        create_resource_context_v1(
            ResourceRequestV1::ExplicitV1(l),
            LedgerSlotsV1 {
                jobs: 1,
                owners: 4,
                pins: 2,
                reservations: 2,
                metadata_bytes: u64::MAX,
            },
            &NO,
        )
        .unwrap(),
        l,
    )
}
fn compile(shape: Shape) -> StructuredProgram {
    let s = NativeInputSpec {
        desc: Desc {
            kind: Kind::DenseC64,
            shape,
            nnz: 0,
        },
        layout: None,
    };
    let i = vec![("C".into(), s), ("D".into(), s)];
    let seeds = BTreeMap::from([
        (
            "C".into(),
            OwnerSeed {
                class: 0,
                bytes: 32,
            },
        ),
        (
            "D".into(),
            OwnerSeed {
                class: 1,
                bytes: 32,
            },
        ),
    ]);
    StructuredProgram::compile_profiled(
        "Z=C; X=real(Z); Y=imag(C); U=real(D); V=imag(D);",
        i,
        super::super::super::native_limits(),
        NativeBindingPolicy::FreshInputsFrozen,
        &seeds,
        0,
        16 * 1024 * 1024,
        GemmProfile::OrdinaryF64V1,
    )
    .unwrap()
}
fn proof(p: &StructuredProgram) -> &OwnerProof {
    let Node::Region { owner, .. } = &p.tree.nodes[0] else {
        panic!()
    };
    owner
}
#[test]
fn n7e1_r_actual_root_plane_resealed_counterfeit_and_equal_bytes() {
    let (c, l) = ctx();
    let j = c.open_job(l, &NO).unwrap();
    let a = Input::new();
    let b = Input::new();
    let shape = Shape::new(&[2, 1], native_layout::POLICY).unwrap();
    let va = a.load(&j, shape);
    let vb = b.load(&j, shape);
    let oa = va.native_complex_owners().unwrap();
    let ob = vb.native_complex_owners().unwrap();
    assert!(!oa[0].same_owner(&oa[1]) && !oa[0].same_owner(&ob[0]) && !oa[1].same_owner(&ob[1]));
    let base = Session {
        bindings: BTreeMap::from([("C".into(), va.clone()), ("D".into(), vb.clone())]),
    };
    let project = |v: &Arc<Value>, plane: usize| {
        Arc::new(Value::dense(Dense::from_proven_tracked_f64(
            shape,
            v.native_complex_owners().unwrap()[plane].clone(),
        )))
    };
    let mut stage = Session {
        bindings: base.bindings.clone(),
    };
    for (n, v) in [
        ("Z", va.clone()),
        ("X", project(&va, 0)),
        ("Y", project(&va, 1)),
        ("U", project(&vb, 0)),
        ("V", project(&vb, 1)),
    ] {
        stage.bindings.insert(n.into(), v);
    }
    let p = compile(shape);
    assert!(p.verify_witness().is_ok());
    assert!(
        p.root_owner
            .check(&base, OwnerScope::Root(&base), ROOT, 0)
            .is_ok()
    );
    assert!(
        proof(&p)
            .check(&stage, OwnerScope::Root(&base), ROOT, 0)
            .is_ok()
    );
    for wrong in ["\0IC", "\0RD", "\0QC", "\0R", "\0Rbad-name"] {
        let mut p = compile(shape);
        let Node::Region { owner, .. } = &mut p.tree.nodes[0] else {
            panic!()
        };
        let row = owner.0.iter_mut().find(|(n, _, _)| n == "X").unwrap();
        assert_eq!(row.2.as_deref(), Some("\0RC"));
        row.2 = Some(wrong.into());
        p.witness = p.seal();
        assert!(p.verify_witness().is_ok(), "resealed actual owner witness");
        assert_eq!(
            proof(&p)
                .check(&stage, OwnerScope::Root(&base), ROOT, 0)
                .unwrap_err()
                .code,
            "R_CONTROL_PROOF"
        );
    }
    let old = stage.bindings.insert("X".into(), project(&va, 1)).unwrap();
    assert_eq!(
        proof(&p)
            .check(&stage, OwnerScope::Root(&base), ROOT, 0)
            .unwrap_err()
            .code,
        "R_CONTROL_PROOF"
    );
    stage.bindings.insert("X".into(), old);
    let old = stage.bindings.insert("Z".into(), vb.clone()).unwrap();
    assert_eq!(
        proof(&p)
            .check(&stage, OwnerScope::Root(&base), ROOT, 0)
            .unwrap_err()
            .code,
        "R_CONTROL_PROOF"
    );
    stage.bindings.insert("Z".into(), old);
    let swapped = Arc::new(Value::dense(
        Dense::from_proven_tracked_c64(shape, [oa[1].clone(), oa[0].clone()]).unwrap(),
    ));
    stage.bindings.insert("Z".into(), swapped);
    assert_eq!(
        proof(&p)
            .check(&stage, OwnerScope::Root(&base), ROOT, 0)
            .unwrap_err()
            .code,
        "R_CONTROL_PROOF"
    );
    let s = c.snapshot().unwrap();
    assert_eq!(
        (
            s.work_spent,
            s.payload_spent,
            s.accepted_allocations,
            s.committed_bytes
        ),
        (24, 64, 4, 64)
    );
    drop((stage, base, va, vb));
    drop(j);
    let s = c.snapshot().unwrap();
    assert_eq!(
        (
            s.committed_bytes,
            s.pending_bytes,
            s.live_owners,
            s.live_pin_slots,
            s.live_reservations,
            s.active_jobs
        ),
        (0, 0, 0, 0, 0, 0)
    );
}
