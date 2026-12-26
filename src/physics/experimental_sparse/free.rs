//! Explicit experimental policy: deterministic minimum live degree on the free column-intersection graph.
//! Structural pattern only: no approximate numeric normal equations, no symmetry assumption on A.
use super::{Answer, Budget, Entry, R, Refusal, charge};
use std::collections::BTreeSet;

/// Numeric fill and reproducible capacity are different: the symbolic free
/// column graph is dropped before LU. Both phases share the same user cap.
#[derive(Debug)]
pub(crate) struct FreeAnswer {
    pub numeric: Answer,
    pub required: Budget,
}
#[derive(Default, Debug)]
pub(crate) struct Report {
    pub reached: bool,
    pub fixed: usize,
    pub free: usize,
    pub applied: bool,
    pub work: usize,
    pub graph_peak: usize,
    pub edges_added: usize,
}
// A projected row of width d induces d(d-1)/2 undirected pairs. Bound while
// inserting, *before* growth, and account for the memberships of the input rows
// until they and the column-graph construction overlap no longer.
fn edge(
    g: &mut [BTreeSet<usize>],
    pair: (usize, usize),
    mem: &mut usize,
    t: &mut Report,
    w: &mut usize,
    b: Budget,
) -> R<()> {
    let (i, j) = pair;
    charge(w, b.work, 1)?;
    if !g[i].contains(&j) {
        if *mem > b.slots.saturating_sub(2) || b.slots < 2 {
            return Err(Refusal::Slots);
        }
        charge(w, b.work, 2)?;
        g[i].insert(j);
        g[j].insert(i);
        *mem += 2;
        t.graph_peak = t.graph_peak.max(*mem);
        t.edges_added += 1;
    }
    Ok(())
}

pub(super) fn apply(
    entries: &[Entry],
    fixed: usize,
    maps: (&mut [usize], &mut [usize]),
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
    let result = (|| {
        let mut rows = vec![BTreeSet::new(); f];
        let mut g = vec![BTreeSet::new(); f];
        let mut mem = 0usize;
        for &(i, j, _) in entries {
            charge(w, b.work, 1)?;
            let a = rr[i];
            let c = cc[j];
            if a >= fixed && c >= fixed {
                // Detect duplicates before consuming a membership; there is still a
                // full duplicate check in the unchanged numeric preparation.
                if !rows[a - fixed].insert(c - fixed) {
                    return Err(Refusal::Duplicate);
                }
                mem += 1;
            }
        }
        t.graph_peak = mem;
        for row in rows {
            charge(w, b.work, 1)?;
            for &i in &row {
                charge(w, b.work, 1)?;
                for &j in row.range(i + 1..) {
                    edge(&mut g, (i, j), &mut mem, t, w, b)?;
                }
            }
            mem -= row.len();
        }
        let mut todo = BTreeSet::new();
        for (i, l) in g.iter().enumerate() {
            charge(w, b.work, 1)?;
            todo.insert((l.len(), i));
        }
        let mut perm = vec![usize::MAX; f];
        for pos in 0..f {
            charge(w, b.work, 1)?;
            let (_, v) = todo.pop_first().ok_or(Refusal::Coordinate)?;
            perm[v] = pos;
            let adj = std::mem::take(&mut g[v]);
            for &i in &adj {
                charge(w, b.work, 2)?;
                todo.remove(&(g[i].len(), i));
                g[i].remove(&v);
                // The second membership still lives in adj until this iteration ends.
                mem -= 1;
            }
            for &i in &adj {
                charge(w, b.work, 1)?;
                for &j in adj.range(i + 1..) {
                    edge(&mut g, (i, j), &mut mem, t, w, b)?;
                }
            }
            for &i in &adj {
                charge(w, b.work, 1)?;
                todo.insert((g[i].len(), i));
            }
            mem -= adj.len();
        }
        // Common simultaneous change of already-matched structural axes is a
        // coordinate relabeling, NOT a claim of matrix symmetry. Fixed prefix and
        // original equation/unknown pairing persist. The numeric factorizer can
        // still pivot rows. All RHS and returned x use the original old->new maps.
        for map in [rr, cc] {
            for v in map {
                charge(w, b.work, 1)?;
                if *v >= fixed {
                    *v = fixed + perm[*v - fixed];
                }
            }
        }
        t.applied = true;
        Ok(())
    })();
    t.work = (*w).min(b.work) - start;
    result
}

impl Report {
    pub(crate) fn stage(&self) -> &'static str {
        if !self.reached {
            "not_reached"
        } else if self.free < 64 {
            "ineligible"
        } else if self.applied {
            "applied"
        } else {
            "incomplete"
        }
    }
}
// Aggregate successful corrections in fixed space, not one record per time step.
#[derive(Default)]
pub(crate) struct Receipt {
    applied: usize,
    ineligible: usize,
    work: usize,
    symbolic: usize,
    joint: usize,
    pinned: usize,
    free: usize,
}
impl Receipt {
    pub(crate) fn record(&mut self, r: &Report, required: Budget) {
        self.applied += usize::from(r.applied);
        self.ineligible += usize::from(!r.applied);
        self.work += r.work;
        self.symbolic = self.symbolic.max(r.graph_peak);
        self.joint = self.joint.max(required.slots);
        self.pinned = self.pinned.max(r.fixed);
        self.free = self.free.max(r.free);
    }
    pub(crate) fn fragment(&self) -> String {
        format!(
            r#","free_order":{{"policy":"pinned-free-column-minimum-live-degree","applied":{},"ineligible":{},"symbolic_work":{},"peak_symbolic_memberships":{},"joint_required_slots":{},"max_pinned":{},"max_free":{}}}"#,
            self.applied,
            self.ineligible,
            self.work,
            self.symbolic,
            self.joint,
            self.pinned,
            self.free
        )
    }
}
