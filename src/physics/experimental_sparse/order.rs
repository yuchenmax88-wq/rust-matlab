//! Bounded symmetric reverse Cuthill–McKee candidate. No device names, sizes of
//! a particular mesh, coordinates, coefficients or oracle answers used.
use super::{Entry, Ordering, R, Stage, charge, tick};
use std::collections::{BTreeSet, VecDeque};

/// The incoming maps are identities: caller disables this when ANY singleton
/// constraint was pinned. A common permutation in both axes preserves the
/// original equation/unknown pairing. Return old-index -> new-position.
pub(super) enum Proposal {
    Asymmetric,
    NoGain,
    Apply(Vec<usize>, usize),
}
pub(super) fn propose(
    n: usize,
    entries: &[Entry],
    old_bw: usize,
    work: &mut usize,
    limit: usize,
) -> R<Proposal> {
    let mut graph = vec![BTreeSet::<usize>::new(); n];
    for &(i, j, _) in entries {
        tick(work, limit)?;
        if i != j {
            graph[i].insert(j); // one insertion attempt per directed input entry
        }
    }
    // Do not symmetrize a directed problem or guess matches between equations
    // and unknowns. Every directed original neighbor must have its reverse.
    for (i, adj) in graph.iter().enumerate() {
        tick(work, limit)?;
        for &j in adj {
            tick(work, limit)?;
            if !graph[j].contains(&i) {
                return Ok(Proposal::Asymmetric);
            }
        }
    }
    let key = |i: usize| (graph[i].len(), i);
    let mut unseen = BTreeSet::new();
    for i in 0..n {
        tick(work, limit)?;
        unseen.insert(key(i));
    }
    let mut bfs = Vec::with_capacity(n);
    let mut q = VecDeque::new();
    while let Some((_, root)) = unseen.pop_first() {
        tick(work, limit)?;
        q.push_back(root);
        while let Some(i) = q.pop_front() {
            tick(work, limit)?;
            bfs.push(i);
            let mut next = BTreeSet::new();
            for &j in &graph[i] {
                tick(work, limit)?;
                if unseen.remove(&key(j)) {
                    tick(work, limit)?;
                    next.insert(key(j));
                }
            }
            for (_, j) in next {
                tick(work, limit)?;
                q.push_back(j);
            }
        }
    }
    let mut perm = vec![0; n];
    for (k, i) in bfs.into_iter().rev().enumerate() {
        tick(work, limit)?;
        perm[i] = k;
    }
    // Strict improvement in measured structural semibandwidth. Not a proof
    // that every nonsymmetric partial-pivot factorization will be cheaper.
    let mut new_bw = 0;
    for &(i, j, _) in entries {
        tick(work, limit)?;
        new_bw = usize::max(new_bw, perm[i].abs_diff(perm[j]));
    }
    Ok(if new_bw < old_bw {
        Proposal::Apply(perm, new_bw)
    } else {
        Proposal::NoGain
    })
}

impl Ordering {
    // Skip tiny or width-one systems and never disturb pinned singleton constraints.
    // The proposal never sees device names, population-specific constants or an oracle.
    pub(super) fn consider(
        &mut self,
        entries: &[Entry],
        fixed: usize,
        old_bw: usize,
        maps: (&mut [usize], &mut [usize]),
        work: &mut usize,
        limit: usize,
    ) -> R<()> {
        let (rmap, cmap) = maps;
        let n = rmap.len();
        self.stage = Stage::Ineligible;
        self.bandwidth_in = old_bw;
        self.bandwidth_used = old_bw;
        if n >= 64 && fixed == 0 && old_bw > 1 {
            let start = *work;
            self.stage = Stage::Checking;
            let result = (|| -> R<()> {
                match propose(n, entries, old_bw, work, limit)? {
                    Proposal::Asymmetric => self.stage = Stage::Asymmetric,
                    Proposal::NoGain => self.stage = Stage::NoGain,
                    Proposal::Apply(perm, width) => {
                        for (i, pos) in perm.into_iter().enumerate() {
                            charge(work, limit, 2)?;
                            rmap[i] = pos;
                            cmap[i] = pos;
                        }
                        self.stage = Stage::Applied;
                        self.bandwidth_used = width;
                    }
                }
                Ok(())
            })();
            self.work = (*work).min(limit) - start;
            result?;
        }
        Ok(())
    }
}
