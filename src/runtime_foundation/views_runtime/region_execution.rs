//! Private staged v7 region boundary; numeric VM remains the sole evaluator.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RegisterLifetime {
    Retain,
    Drop,
}
#[cfg_attr(any(all(test, feature = "runtime-mixed-csc-experimental"),feature="runtime-mixed-array-experimental"),rustfmt::skip)] pub(super) struct RegionRun<'a> {
    pub(super) plan: &'a Plan,
    pub(super) limits: Limits,
    pub(super) estimate: Estimate,
    pub(super) bounds: &'a [u64],
    pub(super) prior: usize,
    pub(super) lifetime: RegisterLifetime, #[cfg(feature = "runtime-mixed-csc-experimental")] pub(super) csc:Option<&'a csc_proof::CscExecution<'a>>, #[cfg(feature = "runtime-mixed-array-experimental")] pub(super) array:Option<&'a array_proof::ArrayExecution>,
}
pub(super) struct RegionOutcome<C> {
    pub(super) kernels: usize,
    pub(super) total_kernels: usize,
    pub(super) registers: Option<Vec<Arc<Value>>>,
    pub(super) witness: C,
}

// Caller has already verified/admitted this v7 plan. The last session is the
// private staged target; earlier active frames are only visible to the hooks.
// A failed after hook may leave that private target modified. The enclosing
// transaction owner must discard it (and speculative EvalState counters).
#[cfg_attr(any(all(test, feature = "runtime-mixed-csc-experimental"),feature="runtime-mixed-array-experimental"),rustfmt::skip)] pub(super) fn execute_numeric_region<E, B, C>(
    run: RegionRun<'_>,
    state: &mut EvalState,
    active: &mut [Session],
    mut probe: impl FnMut(Span, usize) -> bool,
    mut map_numeric_error: impl FnMut(Failure) -> E,
    before_bind: impl FnOnce(&[Session], &[Arc<Value>], usize) -> Result<B, E>,
    after_bind: impl FnOnce(&[Session], B, usize) -> Result<C, E>,
) -> Result<RegionOutcome<C>, E> { #[cfg(feature="runtime-mixed-array-experimental")] if (run.plan.version==9)!=run.array.is_some(){return Err(map_numeric_error(err("R_PLAN_PROFILE",ROOT)));}
    #[cfg(test)]
    observer::entry();
    let RegionRun {
        plan,
        limits,
        estimate,
        bounds,
        prior,
        lifetime, #[cfg(feature = "runtime-mixed-csc-experimental")] csc, #[cfg(feature = "runtime-mixed-array-experimental")] array,
    } = run;
    debug_assert!(plan.version==7 || cfg!(feature = "runtime-mixed-csc-experimental") && plan.version==8 || cfg!(feature="runtime-mixed-array-experimental") && plan.version==9);
    let frame = active.last().expect("admitted region has a staged frame");
    state.bounds = bounds.to_vec();
    #[cfg(test)]
    observer::eval();
    let (regs, receipt) = eval_verified_mode(
        plan,
        frame,
        limits,
        estimate,
        &mut |s, k| {
            if probe(s, prior + k) {
                Err(failure("R_CANCELLED", s, k))
            } else {
                Ok(())
            }
        },
        Some(state), #[cfg(feature = "runtime-mixed-csc-experimental")] csc, #[cfg(feature = "runtime-mixed-array-experimental")] array, #[cfg(feature="runtime-scalable-value-experimental")] None,
    )
    .map_err(|mut f| {
        f.kernels_started += prior;
        map_numeric_error(f)
    })?;
    let total = prior + receipt.kernels;
    let before = before_bind(active, &regs, total)?;
    let frame = active
        .last_mut()
        .expect("admitted region has a staged frame");
    bind_numeric_registers(plan, frame, &regs);
    let registers = match lifetime {
        RegisterLifetime::Retain => Some(regs),
        RegisterLifetime::Drop => {
            drop(regs);
            None
        }
    };
    let witness = after_bind(active, before, total)?;
    Ok(RegionOutcome {
        kernels: receipt.kernels,
        total_kernels: total,
        registers,
        witness,
    })
}

pub(super) fn bind_numeric_registers(plan: &Plan, frame: &mut Session, regs: &[Arc<Value>]) {
    #[cfg(test)]
    observer::binding();
    for (n, i) in &plan.binds {
        frame.bindings.insert(n.clone(), regs[*i].clone());
        #[cfg(test)]
        observer::insert();
    }
}

#[cfg(test)]
pub(super) mod observer {
    use std::cell::Cell;
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub(crate) struct Counts {
        pub(crate) entries: usize,
        pub(crate) evals: usize,
        pub(crate) bindings: usize,
        pub(crate) inserts: usize,
    }
    thread_local! {
        static COUNTS: Cell<Counts> = const { Cell::new(Counts { entries: 0, evals: 0, bindings: 0, inserts: 0 }) };
    }
    fn update(f: impl FnOnce(&mut Counts)) {
        COUNTS.with(|c| {
            let mut v = c.get();
            f(&mut v);
            c.set(v);
        });
    }
    pub(super) fn entry() {
        update(|v| v.entries += 1);
    }
    pub(super) fn eval() {
        update(|v| v.evals += 1);
    }
    pub(super) fn binding() {
        update(|v| v.bindings += 1);
    }
    pub(super) fn insert() {
        update(|v| v.inserts += 1);
    }
    pub(crate) fn take() -> Counts {
        COUNTS.with(|c| c.take())
    }
}
#[cfg(test)]
mod tests {
    use super::observer::{self, Counts};
    use super::*;
    use crate::runtime_foundation::views_runtime::native_branch::{
        compile_native, execute_native, execute_native_retaining,
    };
    use std::sync::Weak;

    fn scalar(x: f64) -> Arc<Value> {
        let l = Limits::default();
        Arc::new(
            Value::from_owned_dense_f64(Shape::new(&[1, 1], l.value).unwrap(), vec![x], l.value)
                .unwrap(),
        )
    }
    fn session(x: f64) -> Session {
        Session {
            bindings: BTreeMap::from([("X".to_owned(), scalar(x))]),
        }
    }
    fn raw(v: &Value) -> u64 {
        v.dense_f64_at(&[0, 0]).unwrap().to_bits()
    }
    fn state() -> EvalState {
        EvalState {
            bounds: vec![],
            resident: ViewLimits::default().resident,
            storage: StorageReceipt::default(),
            sparse: None,
        }
    }
    fn compile(src: &str, base: &Session) -> Plan {
        let l = Limits::default();
        let inputs = base
            .bindings
            .iter()
            .map(|(n, v)| (n.clone(), inspect(v, l, ROOT).unwrap().0))
            .collect();
        compile_signature_version(src, inputs, l, 7).unwrap()
    }
    fn run<'a>(
        p: &'a Plan,
        bounds: &'a [u64],
        prior: usize,
        lifetime: RegisterLifetime,
    ) -> RegionRun<'a> {
        let limits = Limits::default();
        RegionRun {
            plan: p,
            limits,
            estimate: verify_signature_version(p, &p.inputs, limits, 7).unwrap(),
            bounds,
            prior,
            lifetime,
            #[cfg(feature = "runtime-mixed-csc-experimental")]
            csc: None,
            #[cfg(feature = "runtime-mixed-array-experimental")]
            array: None,
        }
    }
    fn counts(entries: usize, bindings: usize, inserts: usize) -> Counts {
        Counts {
            entries,
            evals: entries,
            bindings,
            inserts,
        }
    }
    #[test]
    fn runtime_a03e0a_shared_retention_hooks_and_global_probes() {
        for lifetime in [RegisterLifetime::Drop, RegisterLifetime::Retain] {
            let parent = session(9.);
            let base = session(2.);
            let ancestor = parent.bindings["X"].clone();
            let external = base.bindings["X"].clone();
            let p = compile("X=gemm_f64(X,[2]);X=gemm_f64(X,[3]);", &base);
            let bounds = vec![8; p.inst.len()];
            let mut active = [
                parent,
                Session {
                    bindings: base.bindings.clone(),
                },
            ];
            let first = p.binds[0].1;
            let last = p.binds[1].1;
            let mut st = state();
            let prior = 7;
            let mut probes = Vec::new();
            observer::take();
            let out = execute_numeric_region(
                run(&p, &bounds, prior, lifetime),
                &mut st,
                &mut active,
                |s, k| {
                    probes.push((s, k));
                    false
                },
                std::convert::identity,
                |maps, regs, total| {
                    assert_eq!(total, 11);
                    assert_eq!(regs.len(), p.inst.len());
                    assert!(Arc::ptr_eq(&maps[0].bindings["X"], &ancestor));
                    assert!(Arc::ptr_eq(&maps[1].bindings["X"], &external));
                    assert_eq!(raw(&regs[first]), 4f64.to_bits());
                    assert_eq!(raw(&regs[last]), 12f64.to_bits());
                    Ok((Arc::downgrade(&regs[first]), Arc::downgrade(&regs[last])))
                },
                |maps, witness: (Weak<Value>, Weak<Value>), total| {
                    assert_eq!(total, 11);
                    assert_eq!(
                        witness.0.upgrade().is_some(),
                        lifetime == RegisterLifetime::Retain
                    );
                    let committed = &maps[1].bindings["X"];
                    let v = witness.1.upgrade().unwrap();
                    assert!(Arc::ptr_eq(committed, &v) && committed.shares_dense_backing(&v));
                    assert!(std::ptr::eq(
                        committed.dense_f64_at(&[0, 0]).unwrap(),
                        v.dense_f64_at(&[0, 0]).unwrap()
                    ));
                    assert_eq!(raw(committed), 12f64.to_bits());
                    assert!(Arc::ptr_eq(&maps[0].bindings["X"], &ancestor));
                    assert_eq!(raw(&maps[0].bindings["X"]), 9f64.to_bits());
                    Ok(witness)
                },
            )
            .unwrap();
            assert_eq!(
                (out.kernels, out.total_kernels, st.storage.gemm_calls),
                (4, 11, 2)
            );
            assert_eq!(observer::take(), counts(1, 1, 2));
            let mut expected = Vec::new();
            let mut k = prior;
            for ins in &p.inst {
                expected.push((ins.span, k));
                if !matches!(&ins.op, Op::Input(_)) {
                    k += 1;
                }
                expected.push((ins.span, k));
            }
            assert_eq!(probes, expected);
            if let Some(regs) = out.registers {
                assert_eq!(lifetime, RegisterLifetime::Retain);
                assert_eq!(regs.len(), p.inst.len());
                assert!(Arc::ptr_eq(&regs[first], &out.witness.0.upgrade().unwrap()));
                assert!(Arc::ptr_eq(&regs[last], &active[1].bindings["X"]));
                drop(regs);
            } else {
                assert_eq!(lifetime, RegisterLifetime::Drop);
            }
            assert!(out.witness.0.upgrade().is_none());
            assert!(Arc::ptr_eq(&active[0].bindings["X"], &ancestor));
            assert!(Arc::ptr_eq(&base.bindings["X"], &external));
            assert_eq!(raw(&external), 2f64.to_bits());
        }
    }
    #[test]
    fn runtime_a03e0a_refused_hooks_and_late_vm_error() {
        let base = session(2.);
        let original = base.bindings["X"].clone();
        let p = compile("X=gemm_f64(X,[2]);X=gemm_f64(X,[3]);", &base);
        let bounds = vec![8; p.inst.len()];
        for before_fails in [true, false] {
            let mut staged = Session {
                bindings: base.bindings.clone(),
            };
            let mut st = state();
            observer::take();
            let e = execute_numeric_region(
                run(&p, &bounds, 7, RegisterLifetime::Drop),
                &mut st,
                std::slice::from_mut(&mut staged),
                |_, _| false,
                std::convert::identity,
                |_, _, total| {
                    if before_fails {
                        Err(failure("TEST_PRE", ROOT, total))
                    } else {
                        Ok(())
                    }
                },
                |_, (), total| {
                    assert!(!before_fails);
                    Err::<(), _>(failure("TEST_POST", ROOT, total))
                },
            )
            .err()
            .unwrap();
            assert_eq!(
                e,
                failure(
                    if before_fails {
                        "TEST_PRE"
                    } else {
                        "TEST_POST"
                    },
                    ROOT,
                    11
                )
            );
            assert_eq!(
                observer::take(),
                counts(
                    1,
                    usize::from(!before_fails),
                    if before_fails { 0 } else { 2 }
                )
            );
            if before_fails {
                assert!(Arc::ptr_eq(&staged.bindings["X"], &original));
            } else {
                assert_eq!(raw(&staged.bindings["X"]), 12f64.to_bits());
            }
            drop(staged); // enclosing transaction discards private stage on refusal
            assert!(Arc::ptr_eq(&base.bindings["X"], &original));
            assert_eq!(raw(&original), 2f64.to_bits());
        }
        for threshold in [7, 9] {
            let mut staged = Session {
                bindings: base.bindings.clone(),
            };
            let mut st = state();
            observer::take();
            let e = execute_numeric_region(
                run(&p, &bounds, 7, RegisterLifetime::Drop),
                &mut st,
                std::slice::from_mut(&mut staged),
                |_, k| k >= threshold,
                std::convert::identity,
                |_, _, _| -> R<()> { panic!("before hook after cancelled eval") },
                |_, (), _| -> R<()> { panic!("after hook after cancelled eval") },
            )
            .err()
            .unwrap();
            let expected_span = if threshold == 7 {
                p.inst[0].span
            } else {
                p.inst[p.binds[0].1].span
            };
            assert_eq!(e, failure("R_CANCELLED", expected_span, threshold));
            assert_eq!(st.storage.gemm_calls, usize::from(threshold == 9));
            assert_eq!(observer::take(), counts(1, 0, 0));
            assert!(Arc::ptr_eq(&staged.bindings["X"], &original));
        }
        let p = compile("X=gemm_f64(X,[2]);X=gemm_f64(X,[1e308]);", &base);
        let bounds = vec![8; p.inst.len()];
        let mut staged = Session {
            bindings: base.bindings.clone(),
        };
        let mut st = state();
        observer::take();
        let e = execute_numeric_region(
            run(&p, &bounds, 7, RegisterLifetime::Drop),
            &mut st,
            std::slice::from_mut(&mut staged),
            |_, _| false,
            std::convert::identity,
            |_, _, _| -> R<()> { panic!("before hook after failed eval") },
            |_, (), _| -> R<()> { panic!("after hook after failed eval") },
        )
        .err()
        .unwrap();
        assert_eq!(
            e,
            failure("R4_GEMM_NONFINITE_OUTPUT", p.inst[p.binds[1].1].span, 11)
        );
        assert_eq!(st.storage.gemm_calls, 1);
        assert_eq!(observer::take(), counts(1, 0, 0));
        assert!(Arc::ptr_eq(&staged.bindings["X"], &original));
        assert_eq!(raw(&original), 2f64.to_bits());
    }
    #[test]
    fn runtime_a03e0a_alias_only_and_empty_dispatch() {
        let mut base = session(-0.);
        let original = base.bindings["X"].clone();
        let p = compile("Y=X;", &base);
        observer::take();
        let mut probes = 0;
        let out = execute_numeric_region(
            run(&p, &[8], 12, RegisterLifetime::Drop),
            &mut state(),
            std::slice::from_mut(&mut base),
            |_, k| {
                assert_eq!(k, 12);
                probes += 1;
                false
            },
            std::convert::identity,
            |maps, regs, k| {
                assert_eq!(k, 12);
                assert_eq!(maps[0].bindings.len(), 1);
                assert_eq!(regs.len(), 1);
                Ok(())
            },
            |maps, (), k| {
                assert_eq!(k, 12);
                assert!(Arc::ptr_eq(&maps[0].bindings["Y"], &original));
                Ok(())
            },
        )
        .unwrap();
        assert_eq!((out.kernels, out.total_kernels, probes), (0, 12, 2));
        assert_eq!(raw(&base.bindings["Y"]), (-0f64).to_bits());
        assert_eq!(observer::take(), counts(1, 1, 1));
        let mut empty = Session::default();
        let p = compile_ast_version("", vec![], vec![], Limits::default(), 7).unwrap();
        let out = execute_numeric_region(
            run(&p, &[], 12, RegisterLifetime::Retain),
            &mut state(),
            std::slice::from_mut(&mut empty),
            |_, _| panic!("empty region has no instructions"),
            std::convert::identity,
            |maps, regs, k| {
                assert!(maps[0].bindings.is_empty() && regs.is_empty());
                assert_eq!(k, 12);
                Ok(())
            },
            |maps, (), k| {
                assert!(maps[0].bindings.is_empty());
                assert_eq!(k, 12);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!((out.kernels, out.total_kernels), (0, 12));
        assert!(out.registers.unwrap().is_empty());
        assert_eq!(observer::take(), counts(1, 1, 0));
    }
    #[test]
    fn runtime_a03e0a_branch_actual_selected_dispatch_and_pending_retention() {
        let l = ViewLimits::default();
        let mk = |t: f64| {
            let mut b = session(2.);
            b.bindings.insert("T".into(), scalar(t));
            b
        };
        let p = compile_native(
            "if lt(X,T);Y=gemm_f64(X,[2]);Y=gemm_f64(Y,[3]);else;Y=X;end;",
            &mk(3.),
            l,
        )
        .unwrap();
        for (t, taken, k, binds, expected) in [(3., true, 4, 2, 12.), (2., false, 0, 1, 2.)] {
            let mut base = mk(t);
            let original = base.bindings["X"].clone();
            let mut keep = Vec::new();
            observer::take();
            let (r, s) =
                execute_native_retaining(&p, &mut base, l, 0, Some(&mut keep), &mut |_, _| false)
                    .unwrap();
            assert_eq!((s.taken_then, r.legacy.kernels), (taken, k));
            assert_eq!(observer::take(), counts(3, 3, binds));
            let arm = if taken { &p.yes } else { &p.no };
            assert_eq!(
                keep.len(),
                p.pre.inst.len() + arm.inst.len() + p.post.inst.len()
            );
            let idx = p.pre.inst.len() + arm.binds.last().unwrap().1;
            assert!(Arc::ptr_eq(&keep[idx], &base.bindings["Y"]));
            assert_eq!(raw(&keep[idx]), f64::to_bits(expected));
            if taken {
                let intermediate = &keep[p.pre.inst.len() + arm.binds[0].1];
                assert_eq!(raw(intermediate), 4f64.to_bits());
                assert!(!intermediate.shares_dense_backing(&base.bindings["Y"]));
            }
            assert!(Arc::ptr_eq(&base.bindings["X"], &original));
        }
        let mut base = mk(3.);
        observer::take();
        let e = execute_native(
            &p,
            &mut base,
            ViewLimits { resident: 0, ..l },
            0,
            &mut |_, _| false,
        )
        .unwrap_err();
        assert_eq!((e.kind, e.kernels_started), ("R3_RESIDENT_LIMIT", 0));
        assert_eq!(observer::take(), Counts::default());
        assert!(!base.bindings.contains_key("Y"));
        let mut base = mk(3.);
        let sentinel = scalar(99.);
        let mut keep = vec![sentinel.clone()];
        observer::take();
        let e = execute_native_retaining(
            &p,
            &mut base,
            l,
            0,
            Some(&mut keep),
            &mut |checkpoint, _| {
                checkpoint == crate::runtime_foundation::control::Checkpoint::BeforeCommit
            },
        )
        .unwrap_err();
        assert_eq!((e.kind, e.kernels_started), ("R_CANCELLED", 4));
        assert_eq!(observer::take(), counts(3, 3, 2));
        assert_eq!(keep.len(), 1);
        assert!(Arc::ptr_eq(&keep[0], &sentinel));
        assert!(!base.bindings.contains_key("Y"));
    }
    #[cfg(feature = "runtime-foundation-experimental")]
    #[test]
    fn runtime_a03e0a_host_repeat_and_functions_actual_dispatch() {
        use super::super::host::{
            FunctionPlan, Handle, InputSpec, JobLimits, RepeatPlan, execute_functions,
            execute_repeat,
        };
        let off = AtomicBool::new(false);
        let l = JobLimits::default();
        let specs = [
            InputSpec::dense("M", [1, 1], 8, false),
            InputSpec::dense("N", [1, 1], 8, false),
            InputSpec::dense("X", [1, 1], 8, false),
        ];
        let p =
            RepeatPlan::compile("Saved=X;repeat(N,4);X=gemm_f64(M,X);end;Y=X;", &specs).unwrap();
        let seed = |n: f64| {
            vec![
                ("M".into(), Handle::dense([1, 1], vec![2.]).unwrap()),
                ("N".into(), Handle::dense([1, 1], vec![n]).unwrap()),
                ("X".into(), Handle::dense([1, 1], vec![3.]).unwrap()),
            ]
        };
        for n in [0usize, 3] {
            let v = seed(n as f64);
            observer::take();
            let r = execute_repeat(&p, &v, &[], l, &off).unwrap();
            assert_eq!(observer::take(), counts(n + 2, n + 2, n + 2));
            assert_eq!(r.receipt.total_kernels, n);
            assert_eq!(
                r.get("Y").unwrap().as_f64().unwrap(),
                [3. * 2f64.powi(n as i32)]
            );
            assert!(r.get("Saved").unwrap().same_handle(&v[2].1));
        }
        observer::take();
        assert_eq!(
            execute_repeat(&p, &seed(5.), &[], l, &off)
                .unwrap_err()
                .code,
            "R_A03C_COUNT"
        );
        assert_eq!(observer::take(), Counts::default());
        let p=FunctionPlan::compile("function R=leaf(M,S);R=gemm_f64(M,S);end;function R=twice(M,S);T=call(leaf,M,S);R=call(leaf,M,T);end;Saved=X;Y=call(twice,M,X);",&[specs[0].clone(),specs[2].clone()]).unwrap();
        let mut v = seed(0.);
        v.remove(1);
        observer::take();
        let r = execute_functions(&p, &v, &[], l, &off).unwrap();
        assert_eq!(observer::take(), counts(3, 3, 3));
        assert_eq!(
            (
                r.receipt.numeric_regions_executed,
                r.receipt.total_kernels,
                r.receipt.calls_completed
            ),
            (3, 2, 3)
        );
        assert_eq!(r.get("Y").unwrap().as_f64().unwrap(), [12.]);
        assert!(r.get("Saved").unwrap().same_handle(&v[1].1));
        observer::take();
        assert_eq!(
            execute_functions(
                &p,
                &v,
                &[],
                JobLimits {
                    resident_bytes: 0,
                    ..l
                },
                &off
            )
            .unwrap_err()
            .code,
            "R_A03D_BACKING_LIMIT"
        );
        assert_eq!(observer::take(), Counts::default());
    }
}
