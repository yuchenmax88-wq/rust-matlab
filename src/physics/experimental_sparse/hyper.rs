//! Explicit experimental representation: each input row generates a hyperedge. Eliminating a variable
// replaces its incident hyperedges by one union (less that variable).
use super::{Budget, Entry, R, Refusal, charge, free};
use std::mem::size_of;
const BITS: usize = 64;
pub(super) fn choose(
    entries: &[Entry],
    fixed: usize,
    maps: (&[usize], &[usize]),
    raw: usize,
    w: &mut usize,
    b: Budget,
    t: &mut Report,
) -> R<bool> {
    let (rr, cc) = maps;
    let f = rr.len() - fixed;
    let bank = f * f.div_ceil(BITS); // f <= n <= 4096 from shared numerical preflight
    let dense = |d: usize| d * (d.saturating_sub(1)) > bank;
    if !dense(raw.min(f)) {
        return Ok(false);
    }
    charge(w, b.work, f)?;
    let bytes = f * size_of::<u16>();
    if bytes.div_ceil(8) > b.slots {
        return Err(Refusal::Slots);
    }
    let mut count = vec![0u16; f].into_boxed_slice();
    t.probe_bytes = bytes;
    t.graph_peak = t.graph_peak.max(bytes.div_ceil(8));
    let mut widest = 0;
    for &(i, j, _) in entries {
        charge(w, b.work, 1)?;
        if rr[i] >= fixed && cc[j] >= fixed {
            let a = &mut count[rr[i] - fixed];
            // Even malformed duplicate inputs cannot overflow; the unchanged LU
            // separately rejects duplicates not caught during bit assembly.
            *a = a.saturating_add(1);
            widest = widest.max(usize::from(*a));
        }
    }
    Ok(dense(widest.min(f)))
}
pub(super) fn run(
    entries: &[Entry],
    fixed: usize,
    rr: &mut [usize],
    cc: &mut [usize],
    w: &mut usize,
    b: Budget,
    t: &mut Report,
) -> R<()> {
    let f = rr.len() - fixed;
    let nw = f.div_ceil(BITS);
    let bank = f * nw;
    // Exactly sized owned payload, *not* total-process memory or logical edge count.
    let bytes = (bank + 2 * nw) * size_of::<u64>() + f * size_of::<u16>();
    let units = bytes.div_ceil(8);
    if units > b.slots {
        return Err(Refusal::Slots);
    }
    charge(w, b.work, bank + 2 * nw + f)?;
    let mut g = vec![0u64; bank].into_boxed_slice();
    let mut scratch = vec![0u64; nw].into_boxed_slice();
    let mut live = vec![u64::MAX; nw].into_boxed_slice();
    if !f.is_multiple_of(64) {
        live[nw - 1] = (1u64 << (f % 64)) - 1
    }
    let mut perm = vec![0u16; f].into_boxed_slice();
    t.hyper = true;
    t.bank_words = bank;
    t.hyper_bytes = bytes;
    t.graph_peak = t.graph_peak.max(units);
    for &(i, j, _) in entries {
        charge(w, b.work, 1)?;
        if rr[i] >= fixed && cc[j] >= fixed {
            let a = rr[i] - fixed;
            let c = cc[j] - fixed;
            let mask = 1u64 << (c % 64);
            let cell = &mut g[a * nw + c / 64];
            if *cell & mask != 0 {
                return Err(Refusal::Duplicate);
            }
            *cell |= mask;
            t.members += 1;
        }
    }
    let mut len = f;
    let mut pos = 0;
    while pos < f {
        // A single hyperedge covering all remaining columns certifies a complete
        // live graph: every degree ties, so ascending IDs is the *exact* policy.
        let mut full = false;
        for row in g[..len * nw].chunks_exact(nw) {
            charge(w, b.work, nw)?;
            if row == live.as_ref() {
                full = true;
                break;
            }
        }
        if full {
            for (v, p) in perm.iter_mut().enumerate() {
                charge(w, b.work, 1)?;
                if live[v / 64] & (1u64 << (v % 64)) != 0 {
                    *p = pos as u16;
                    pos += 1
                }
            }
            t.clique_tail = true;
            break;
        }
        let mut choice = None;
        for v in 0..f {
            charge(w, b.work, 1)?;
            let bit = 1u64 << (v % 64);
            if live[v / 64] & bit == 0 {
                continue;
            }
            charge(w, b.work, nw)?;
            scratch.fill(0);
            for row in g[..len * nw].chunks_exact(nw) {
                charge(w, b.work, 1)?;
                if row[v / 64] & bit == 0 {
                    continue;
                }
                charge(w, b.work, nw)?;
                for (a, b) in scratch.iter_mut().zip(row) {
                    *a |= *b
                }
            }
            charge(w, b.work, nw)?;
            scratch[v / 64] &= !bit;
            let d = scratch
                .iter()
                .map(|x| x.count_ones() as usize)
                .sum::<usize>();
            if choice.is_none_or(|(best, _)| d < best) {
                choice = Some((d, v))
            }
        }
        let (degree, v) = choice.ok_or(Refusal::Coordinate)?;
        charge(w, b.work, nw)?;
        scratch.fill(0);
        let bit = 1u64 << (v % 64);
        let mut row = 0;
        while row < len {
            charge(w, b.work, 1)?;
            let off = row * nw;
            if g[off + v / 64] & bit == 0 {
                row += 1;
                continue;
            }
            charge(w, b.work, 2 * nw)?;
            for (s, c) in scratch.iter_mut().zip(&g[off..off + nw]) {
                *s |= *c
            }
            len -= 1;
            g.copy_within(len * nw..(len + 1) * nw, off);
        }
        scratch[v / 64] &= !bit;
        if degree >= 2 {
            // degree>=2 implies at least one incident row was removed.
            charge(w, b.work, nw)?;
            g[len * nw..(len + 1) * nw].copy_from_slice(&scratch);
            len += 1;
        }
        live[v / 64] &= !bit;
        perm[v] = pos as u16;
        pos += 1;
        t.eliminated += 1;
    }
    for map in [rr, cc] {
        for x in map {
            charge(w, b.work, 1)?;
            if *x >= fixed {
                *x = fixed + usize::from(perm[*x - fixed])
            }
        }
    }
    t.applied = true;
    Ok(())
}

#[derive(Default)]
pub(crate) struct Report {
    pub(super) reached: bool,
    pub(crate) fixed: usize,
    pub(crate) free: usize,
    pub(super) hyper: bool,
    pub(super) applied: bool,
    pub(crate) graph_peak: usize,
    pub(crate) work: usize,
    pub(super) members: usize,
    pub(super) bank_words: usize,
    pub(super) probe_bytes: usize,
    pub(super) hyper_bytes: usize,
    pub(super) eliminated: usize,
    pub(super) clique_tail: bool,
    pub(super) tree_memberships: usize,
}
pub(super) fn apply(
    es: &[Entry],
    fixed: usize,
    maps: (&mut [usize], &mut [usize]),
    raw: usize,
    w: &mut usize,
    b: Budget,
    t: &mut Report,
) -> R<()> {
    let (rr, cc) = maps;
    let f = rr.len() - fixed;
    t.reached = true;
    t.fixed = fixed;
    t.free = f;
    if f < 64 {
        return Ok(());
    }
    let start = *w;
    let status = (|| {
        if choose(es, fixed, (rr, cc), raw, w, b, t)? {
            return run(es, fixed, rr, cc, w, b, t);
        }
        let mut tree = free::Report::default();
        let outcome = free::apply(es, fixed, (rr, cc), w, b, &mut tree);
        t.graph_peak = t.graph_peak.max(tree.graph_peak);
        t.tree_memberships = tree.graph_peak;
        t.applied = tree.applied;
        outcome
    })();
    t.work = (*w).min(b.work) - start;
    status
}
#[derive(Default)]
pub(crate) struct Receipt {
    applied: usize,
    ineligible: usize,
    wide: usize,
    tree: usize,
    work: usize,
    peak: usize,
    joint: usize,
    max_work: usize,
    pinned: usize,
    free: usize,
    members: usize,
    bank: usize,
    probe: usize,
    bytes: usize,
    treeslots: usize,
}
impl Receipt {
    pub(crate) fn record(&mut self, r: &Report, required: Budget) {
        self.applied += usize::from(r.applied);
        self.ineligible += usize::from(!r.applied);
        self.wide += usize::from(r.hyper);
        self.tree += usize::from(r.applied && !r.hyper);
        self.work += r.work;
        self.peak = self.peak.max(r.graph_peak);
        self.joint = self.joint.max(required.slots);
        self.max_work = self.max_work.max(required.work);
        self.pinned = self.pinned.max(r.fixed);
        self.free = self.free.max(r.free);
        self.members = self.members.max(r.members);
        self.bank = self.bank.max(r.bank_words);
        self.probe = self.probe.max(r.probe_bytes);
        self.bytes = self.bytes.max(r.hyper_bytes);
        self.treeslots = self.treeslots.max(r.tree_memberships);
    }
    pub(crate) fn fragment(&self) -> String {
        format!(
            r#","hyper_order":{{"policy":"pinned-free-geometric-hyperedge-or-tree","applied":{},"ineligible":{},"wide_corrections":{},"tree_corrections":{},"symbolic_work":{},"peak_symbolic_budget_units":{},"joint_required_slots":{},"max_correction_work":{},"max_pinned":{},"max_free":{},"max_wide_input_memberships":{},"max_hyperedge_bank_u64_words":{},"peak_probe_payload_bytes":{},"peak_hyperedge_payload_bytes":{},"peak_tree_memberships":{}}}"#,
            self.applied,
            self.ineligible,
            self.wide,
            self.tree,
            self.work,
            self.peak,
            self.joint,
            self.max_work,
            self.pinned,
            self.free,
            self.members,
            self.bank,
            self.probe,
            self.bytes,
            self.treeslots
        )
    }
}

#[cfg(test)]
mod regression {
    use super::super::{Budget, Refusal, solve_free, solve_hyper};
    use super::Report;
    #[test]
    fn refusal_before_allocation_never_reports_the_proposed_payload() {
        let mut rr: Vec<_> = (0..130).collect();
        let mut cc = rr.clone();
        let mut w = 0;
        let mut r = Report::default();
        assert_eq!(
            super::choose(
                &[],
                0,
                (&rr, &cc),
                130,
                &mut w,
                Budget {
                    slots: 32,
                    work: 8000000
                },
                &mut r
            ),
            Err(Refusal::Slots)
        );
        assert_eq!((r.graph_peak, r.probe_bytes), (0, 0));
        w = 0;
        assert_eq!(
            super::run(
                &[],
                0,
                &mut rr,
                &mut cc,
                &mut w,
                Budget {
                    slots: 500,
                    work: 1
                },
                &mut r
            ),
            Err(Refusal::Work)
        );
        assert!(!r.hyper);
        assert_eq!((r.graph_peak, r.hyper_bytes, r.bank_words), (0, 0, 0));
    }
    #[test]
    fn whole_clique_and_partial_clique_do_not_have_the_same_cost() {
        let n = 130;
        let mut a = vec![];
        let mut rhs = vec![0.; n];
        for (i, b) in rhs.iter_mut().enumerate() {
            a.push((i, i, 2.));
            *b = 2.;
            if i + 1 < n {
                a.push((i, i + 1, 0.125));
                *b += 0.125
            } else {
                for j in 0..i {
                    a.push((i, j, 0.03125));
                    *b += 0.03125
                }
            }
        }
        let run = |s, w| {
            let mut r = Report::default();
            let out = solve_hyper(n, &a, &rhs, Budget { slots: s, work: w }, &mut r);
            (out, r)
        };
        let (ans, r) = run(429, 21184);
        let z = ans.unwrap();
        assert!(z.numeric.x.iter().all(|a| *a == 1.));
        assert_eq!((z.required.slots, z.numeric.peak_slots), (429, 388));
        assert_eq!(
            (
                r.members,
                r.bank_words,
                r.hyper_bytes,
                r.probe_bytes,
                r.work
            ),
            (388, 390, 3428, 260, 2212)
        );
        assert_eq!(run(428, 21184).0.unwrap_err(), Refusal::Slots);
        assert_eq!(run(429, 21183).0.unwrap_err(), Refusal::Work);
        assert_eq!(
            solve_free(
                n,
                &a,
                &rhs,
                Budget {
                    slots: 500,
                    work: 8000000
                },
                &mut super::super::free::Report::default()
            )
            .unwrap_err(),
            Refusal::Slots
        );
    }
    #[test]
    fn partial_wide_can_exhaust_work_when_tree_passes() {
        let n = 400;
        let mut a = vec![];
        let mut rhs = vec![0.; n];
        let truth: Vec<_> = (0..n).map(|i| 0.2 + (i % 3) as f64 * 0.03125).collect();
        for (i, b) in rhs.iter_mut().enumerate() {
            a.push((i, i, 4.5125));
            a.push((i, i ^ 1, 0.054321));
            *b = 4.5125 * truth[i] + 0.054321 * truth[i ^ 1];
            if i == 0 {
                for j in (2..n).step_by(2) {
                    a.push((i, j, 0.0045341));
                    *b += 0.0045341 * truth[j];
                }
            }
        }
        let mut r = Report::default();
        let b = Budget::default();
        assert_eq!(
            solve_hyper(n, &a, &rhs, b, &mut r).unwrap_err(),
            Refusal::Work
        );
        assert!(r.hyper);
        let z = solve_free(n, &a, &rhs, b, &mut super::super::free::Report::default()).unwrap();
        assert_eq!((z.required.slots, z.required.work), (41199, 1645585));
    }
}
