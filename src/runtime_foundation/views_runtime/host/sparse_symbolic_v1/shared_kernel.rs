//! Shared private metered structural traversals. The caller owns admission,
//! allocation, copies (legacy only), drops, serialization and publication.
use super::{Co, G, Ph, co, col, word};
use std::ops::Range;

mod sealed {
    pub trait Index {}
    impl Index for u32 {}
    impl Index for u64 {}
    pub trait Total {}
    impl Total for u64 {}
    impl Total for u128 {}
}
pub(crate) trait IndexWord: sealed::Index + Copy + Eq + Ord {
    const ZERO: Self;
    const ONE: Self;
    const SENT: Self;
    fn to_u64(self) -> u64;
    fn from_u64(value: u64) -> Option<Self>;
    fn checked_add(self, rhs: Self) -> Option<Self>;
}
macro_rules! impl_index {
    ($w:ty) => {
        impl IndexWord for $w {
            const ZERO: Self = 0;
            const ONE: Self = 1;
            const SENT: Self = Self::MAX;
            fn to_u64(self) -> u64 {
                u64::from(self)
            }
            fn from_u64(value: u64) -> Option<Self> {
                Self::try_from(value).ok()
            }
            fn checked_add(self, rhs: Self) -> Option<Self> {
                self.checked_add(rhs)
            }
        }
    };
}
impl_index!(u32);
impl_index!(u64);
pub(crate) trait CountTotal: sealed::Total + Copy + Eq {
    const ZERO: Self;
    fn from_u64(value: u64) -> Self;
    fn checked_add(self, rhs: Self) -> Option<Self>;
    fn checked_mul(self, rhs: Self) -> Option<Self>;
    fn half(self) -> Self;
}
macro_rules! impl_total {
    ($w:ty) => {
        impl CountTotal for $w {
            const ZERO: Self = 0;
            fn from_u64(value: u64) -> Self {
                Self::from(value)
            }
            fn checked_add(self, rhs: Self) -> Option<Self> {
                self.checked_add(rhs)
            }
            fn checked_mul(self, rhs: Self) -> Option<Self> {
                self.checked_mul(rhs)
            }
            fn half(self) -> Self {
                self / 2
            }
        }
    };
}
impl_total!(u64);
impl_total!(u128);

#[derive(Clone, Copy)]
pub(crate) struct Structure<'a> {
    pub ptr: &'a [u64],
    pub rows: &'a [u64],
}
impl Structure<'_> {
    fn range<M: CoreMeter>(&self, j: usize, c: &M) -> Result<Range<usize>, M::Error> {
        let lo = usize::try_from(self.ptr[j]).map_err(|_| c.overflow())?;
        let hi = usize::try_from(self.ptr[j + 1]).map_err(|_| c.overflow())?;
        Ok(lo..hi)
    }
}
#[derive(Clone, Copy)]
pub(crate) enum Order<'a> {
    Natural,
    U32(&'a [u32]),
    #[allow(dead_code)] // test-only wide instantiation now; later typed context order
    U64(&'a [u64]),
}
#[derive(Clone, Copy)]
pub(crate) enum Counter {
    Mirrors,
    Diagonals,
    PermutationWritten,
    PermutationVerified,
    ParentVerified,
    CountUnique,
    EmitUnique,
    LRowsVerified,
    IncCounts,
    IncWrites,
    IncPairsVerified,
}
pub(crate) trait CoreMeter {
    type Error;
    type Total: CountTotal;
    type CountTicket;
    fn begin(&mut self, phase: Ph) -> Result<(), Self::Error>;
    fn charge(&mut self, group: G, coords: Co) -> Result<(), Self::Error>;
    fn identity(&self) -> Self::Error;
    fn overflow(&self) -> Self::Error;
    fn err(&self, code: &'static str) -> Self::Error;
    fn bad_permutation(&mut self, raw: u64) -> Self::Error;
    fn complete(&mut self, field: Counter);
    fn completed(&self, field: Counter) -> u64;
    fn start_count(&mut self, n: u64);
    fn counted_fill(&self) -> u64;
    fn prepare_count_unique(&mut self) -> Result<Self::CountTicket, Self::Error>;
    fn prepare_count_math(
        &mut self,
        ticket: Self::CountTicket,
        _old_count: u64,
    ) -> Result<Self::CountTicket, Self::Error> {
        Ok(ticket)
    }
    fn commit_count_unique(&mut self, ticket: Self::CountTicket);
}
/// Private views of already-reserved storage. The future context writer bounds
/// append by its admitted length; legacy Vec has an exact prior reservation.
pub(crate) trait AppendWords<W: IndexWord> {
    fn words(&self) -> &[W];
    fn words_mut(&mut self) -> &mut [W];
    fn append(&mut self, value: W) -> bool;
}
impl<W: IndexWord> AppendWords<W> for Vec<W> {
    fn words(&self) -> &[W] {
        self
    }
    fn words_mut(&mut self) -> &mut [W] {
        self
    }
    fn append(&mut self, value: W) -> bool {
        self.push(value);
        true
    }
}
pub(crate) trait PairStore<W: IndexWord> {
    fn len_pairs(&self) -> usize;
    fn append_pair(&mut self, pair: [W; 2]) -> bool;
    fn set_pair(&mut self, index: usize, pair: [W; 2]);
    fn pair(&self, index: usize) -> [W; 2];
}
impl<W: IndexWord> PairStore<W> for Vec<[W; 2]> {
    fn len_pairs(&self) -> usize {
        self.len()
    }
    fn append_pair(&mut self, pair: [W; 2]) -> bool {
        self.push(pair);
        true
    }
    fn set_pair(&mut self, index: usize, pair: [W; 2]) {
        self[index] = pair;
    }
    fn pair(&self, index: usize) -> [W; 2] {
        self[index]
    }
}
fn idx<W: IndexWord, M: CoreMeter>(value: W, c: &M) -> Result<usize, M::Error> {
    if value == W::SENT {
        return Err(c.identity());
    }
    usize::try_from(value.to_u64()).map_err(|_| c.overflow())
}
fn index_word<W: IndexWord, M: CoreMeter>(value: usize, c: &M) -> Result<W, M::Error> {
    let x =
        W::from_u64(u64::try_from(value).map_err(|_| c.overflow())?).ok_or_else(|| c.overflow())?;
    if x == W::SENT {
        return Err(c.overflow());
    }
    Ok(x)
}
fn source_index<M: CoreMeter>(v: u64, c: &M) -> Result<usize, M::Error> {
    usize::try_from(v).map_err(|_| c.overflow())
}
fn append<W: IndexWord, M: CoreMeter>(
    buf: &mut impl AppendWords<W>,
    value: W,
    c: &M,
) -> Result<(), M::Error> {
    if !buf.append(value) {
        return Err(c.identity());
    }
    Ok(())
}
fn init_words<W: IndexWord, M: CoreMeter>(
    c: &mut M,
    v: &mut impl AppendWords<W>,
    n: usize,
    value: W,
) -> Result<(), M::Error> {
    for i in 0..n {
        c.charge(G::InitWord, word(i))?;
        append(v, value, c)?;
    }
    Ok(())
}
fn reset_words<W: IndexWord, M: CoreMeter>(
    c: &mut M,
    v: &mut [W],
    value: W,
) -> Result<(), M::Error> {
    for (i, w) in v.iter_mut().enumerate() {
        c.charge(G::InitWord, word(i))?;
        *w = value;
    }
    Ok(())
}

pub(crate) fn symmetry<M: CoreMeter>(
    input: Structure<'_>,
    n: usize,
    c: &mut M,
) -> Result<(), M::Error> {
    c.begin(Ph::Symmetry)?;
    for j in 0..n {
        c.charge(G::SymCol, col(j))?;
        let mut diag = false;
        for s in input.range(j, c)? {
            c.charge(
                G::SymEntry,
                Co {
                    col: Some(j as u64),
                    slot: Some(s as u64),
                    ..Co::default()
                },
            )?;
            let i = source_index(input.rows[s], c)?;
            if i == j {
                diag = true;
                continue;
            }
            let coords = co(j, i, s);
            c.charge(G::MirrorSetup, coords)?;
            let range = input.range(i, c)?;
            let (mut lo, mut hi) = (range.start, range.end);
            let mut found = false;
            while lo < hi {
                c.charge(G::MirrorCompare, coords)?;
                let mid = lo + (hi - lo) / 2;
                let v = input.rows[mid];
                if v == j as u64 {
                    found = true;
                    break;
                }
                if v < j as u64 { lo = mid + 1 } else { hi = mid }
            }
            c.charge(G::MirrorFinish, coords)?;
            if !found {
                return Err(c.err("R_A04_SPS_PATTERN_ASYMMETRY"));
            }
            c.complete(Counter::Mirrors);
        }
        c.charge(G::DiagFinish, col(j))?;
        if !diag {
            return Err(c.err("R_A04_SPS_MISSING_DIAGONAL"));
        }
        c.complete(Counter::Diagonals);
    }
    Ok(())
}
pub(crate) fn permutation<W: IndexWord, M: CoreMeter>(
    order: Order<'_>,
    n: usize,
    p: &mut impl AppendWords<W>,
    q: &mut impl AppendWords<W>,
    c: &mut M,
) -> Result<(), M::Error> {
    init_words(c, q, n, W::SENT)?;
    let q = q.words_mut();
    for k in 0..n {
        c.charge(G::Perm, word(k))?;
        let old = match order {
            Order::Natural => k as u64,
            Order::U32(v) => u64::from(v[k]),
            Order::U64(v) => v[k],
        };
        if old >= n as u64 {
            return Err(c.bad_permutation(old));
        }
        let old_idx = source_index(old, c)?;
        if q[old_idx] != W::SENT {
            return Err(c.bad_permutation(old));
        }
        let old_word = W::from_u64(old).ok_or_else(|| c.overflow())?;
        let k_word = index_word(k, c)?;
        append(p, old_word, c)?;
        q[old_idx] = k_word;
        c.complete(Counter::PermutationWritten);
    }
    let p = p.words();
    for k in 0..n {
        c.charge(G::PermVerify, word(k))?;
        if q[idx(p[k], c)?] != index_word(k, c)? {
            return Err(c.identity());
        }
        c.complete(Counter::PermutationVerified);
    }
    Ok(())
}
fn path_coords<W: IndexWord>(k: usize, i: W, s: usize) -> Co {
    Co {
        col: Some(k as u64),
        row: (i != W::SENT).then_some(i.to_u64()),
        slot: Some(s as u64),
        word: None,
    }
}
pub(crate) fn tree<W: IndexWord, M: CoreMeter>(
    input: Structure<'_>,
    p: &[W],
    q: &[W],
    parent: &mut impl AppendWords<W>,
    ancestor: &mut impl AppendWords<W>,
    c: &mut M,
) -> Result<(), M::Error> {
    let n = p.len();
    init_words(c, parent, n, W::SENT)?;
    init_words(c, ancestor, n, W::SENT)?;
    let parent = parent.words_mut();
    let ancestor = ancestor.words_mut();
    for k in 0..n {
        c.charge(G::TreeCol, col(k))?;
        let old = idx(p[k], c)?;
        for s in input.range(old, c)? {
            c.charge(
                G::TreeMap,
                Co {
                    col: Some(k as u64),
                    slot: Some(s as u64),
                    ..Co::default()
                },
            )?;
            let mut i = q[source_index(input.rows[s], c)?];
            if i.to_u64() >= k as u64 {
                continue;
            }
            loop {
                let coords = path_coords(k, i, s);
                c.charge(G::TreePathCheck, coords)?;
                if i == W::SENT || i.to_u64() >= k as u64 {
                    break;
                }
                c.charge(G::TreePathStep, coords)?;
                let pos = idx(i, c)?;
                let next = ancestor[pos];
                if next != W::SENT && (next <= i || next.to_u64() > k as u64) {
                    return Err(c.identity());
                }
                let kw = index_word(k, c)?;
                ancestor[pos] = kw;
                if next == W::SENT {
                    parent[pos] = kw;
                }
                i = next;
            }
        }
    }
    for i in 0..n {
        c.charge(G::TreeVerify, word(i))?;
        let par = parent[i];
        if par != W::SENT && (par.to_u64() <= i as u64 || par.to_u64() >= n as u64) {
            return Err(c.identity());
        }
        c.complete(Counter::ParentVerified);
    }
    Ok(())
}
enum ReachMode<'a, W: IndexWord> {
    Count,
    Emit { lptr: &'a [W], lrows: &'a mut [W] },
}
#[allow(clippy::too_many_arguments)]
fn reach<W: IndexWord, M: CoreMeter>(
    input: Structure<'_>,
    p: &[W],
    q: &[W],
    parent: &[W],
    mark: &mut [W],
    count: &mut [W],
    mut mode: ReachMode<'_, W>,
    c: &mut M,
) -> Result<(), M::Error> {
    let n = p.len();
    let (col_group, map_group, check_group, step_group, unique_group) = match mode {
        ReachMode::Count => (
            G::ReachCountCol,
            G::ReachCountMap,
            G::ReachCountCheck,
            G::ReachCountStep,
            G::ReachCountUnique,
        ),
        ReachMode::Emit { .. } => (
            G::ReachEmitCol,
            G::ReachEmitMap,
            G::ReachEmitCheck,
            G::ReachEmitStep,
            G::ReachEmitUnique,
        ),
    };
    for k in 0..n {
        c.charge(col_group, col(k))?;
        let old = idx(p[k], c)?;
        for s in input.range(old, c)? {
            c.charge(
                map_group,
                Co {
                    col: Some(k as u64),
                    slot: Some(s as u64),
                    ..Co::default()
                },
            )?;
            let mut j = q[source_index(input.rows[s], c)?];
            if j.to_u64() >= k as u64 {
                continue;
            }
            loop {
                let coords = path_coords(k, j, s);
                c.charge(check_group, coords)?;
                if j.to_u64() == k as u64 {
                    break;
                }
                if j == W::SENT || j.to_u64() > k as u64 {
                    return Err(c.identity());
                }
                let pos = idx(j, c)?;
                let kw = index_word(k, c)?;
                if mark[pos] == kw {
                    break;
                }
                c.charge(step_group, coords)?;
                let next = parent[pos];
                if next == W::SENT || next <= j || next.to_u64() > k as u64 {
                    return Err(c.identity());
                }
                c.charge(unique_group, coords)?;
                match &mut mode {
                    ReachMode::Count => {
                        let ticket = c.prepare_count_unique()?;
                        let old = count[pos];
                        let ticket = c.prepare_count_math(ticket, old.to_u64())?;
                        let next_count = old.checked_add(W::ONE).ok_or_else(|| c.overflow())?;
                        mark[pos] = kw;
                        count[pos] = next_count;
                        c.commit_count_unique(ticket);
                    }
                    ReachMode::Emit { lptr, lrows } => {
                        let dst = idx(count[pos], c)?;
                        if dst >= idx(lptr[pos + 1], c)? || dst >= lrows.len() {
                            return Err(c.identity());
                        }
                        let next_count =
                            count[pos].checked_add(W::ONE).ok_or_else(|| c.overflow())?;
                        mark[pos] = kw;
                        lrows[dst] = kw;
                        count[pos] = next_count;
                        c.complete(Counter::EmitUnique);
                    }
                }
                j = next;
            }
        }
    }
    Ok(())
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn count<W: IndexWord, M: CoreMeter>(
    input: Structure<'_>,
    p: &[W],
    q: &[W],
    parent: &[W],
    mark: &mut impl AppendWords<W>,
    count: &mut impl AppendWords<W>,
    c: &mut M,
) -> Result<M::Total, M::Error> {
    let n = p.len();
    init_words(c, mark, n, W::SENT)?;
    init_words(c, count, n, W::ONE)?;
    c.start_count(n as u64);
    let mark = mark.words_mut();
    let count = count.words_mut();
    reach(input, p, q, parent, mark, count, ReachMode::Count, c)?;
    let mut sum = M::Total::ZERO;
    let mut u = M::Total::ZERO;
    for j in 0..n {
        c.charge(G::CountSumU, col(j))?;
        let v = count[j].to_u64();
        if v == 0 {
            return Err(c.identity());
        }
        let wide = M::Total::from_u64(v);
        sum = sum.checked_add(wide).ok_or_else(|| c.overflow())?;
        let t = wide
            .checked_mul(M::Total::from_u64(v - 1))
            .ok_or_else(|| c.overflow())?
            .half();
        u = u.checked_add(t).ok_or_else(|| c.overflow())?;
    }
    if sum != M::Total::from_u64(c.counted_fill()) {
        return Err(c.identity());
    }
    Ok(u)
}
pub(crate) fn emit_prefix_diag<W: IndexWord, M: CoreMeter>(
    n: usize,
    f: usize,
    lptr: &mut impl AppendWords<W>,
    lrows: &mut impl AppendWords<W>,
    mark: &mut [W],
    count: &mut [W],
    c: &mut M,
) -> Result<(), M::Error> {
    c.charge(G::PrefixInitial, word(0))?;
    append(lptr, W::ZERO, c)?;
    for j in 0..n {
        c.charge(G::LPrefix, col(j))?;
        if count[j] == W::ZERO {
            return Err(c.identity());
        }
        let end = lptr.words()[j]
            .checked_add(count[j])
            .ok_or_else(|| c.overflow())?;
        if idx(end, c)? > f {
            return Err(c.identity());
        }
        append(lptr, end, c)?;
    }
    let lptr = lptr.words();
    if idx(lptr[n], c)? != f {
        return Err(c.identity());
    }
    init_words(c, lrows, f, W::SENT)?;
    reset_words(c, mark, W::SENT)?;
    let lrows = lrows.words_mut();
    for j in 0..n {
        c.charge(G::CursorDiag, col(j))?;
        let s = idx(lptr[j], c)?;
        count[j] = lptr[j].checked_add(W::ONE).ok_or_else(|| c.overflow())?;
        lrows[s] = index_word(j, c)?;
    }
    Ok(())
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn emit_reach_finish<W: IndexWord, M: CoreMeter>(
    input: Structure<'_>,
    p: &[W],
    q: &[W],
    parent: &[W],
    mark: &mut [W],
    count: &mut [W],
    lptr: &[W],
    lrows: &mut [W],
    c: &mut M,
) -> Result<(), M::Error> {
    reach(
        input,
        p,
        q,
        parent,
        mark,
        count,
        ReachMode::Emit { lptr, lrows },
        c,
    )?;
    for j in 0..p.len() {
        c.charge(G::CursorCheck, col(j))?;
        if count[j] != lptr[j + 1] {
            return Err(c.identity());
        }
    }
    if c.completed(Counter::EmitUnique) != c.completed(Counter::CountUnique) {
        return Err(c.identity());
    }
    Ok(())
}
pub(crate) fn l_verify<W: IndexWord, M: CoreMeter>(
    lptr: &[W],
    lrows: &[W],
    n: usize,
    c: &mut M,
) -> Result<(), M::Error> {
    c.begin(Ph::LVerify)?;
    for j in 0..n {
        c.charge(G::LColVerify, col(j))?;
        let (lo, hi) = (idx(lptr[j], c)?, idx(lptr[j + 1], c)?);
        if lo >= hi || hi > lrows.len() || lrows[lo] != index_word(j, c)? {
            return Err(c.identity());
        }
        let mut prior = None;
        for s in lo..hi {
            c.charge(
                G::LRowVerify,
                Co {
                    col: Some(j as u64),
                    slot: Some(s as u64),
                    ..Co::default()
                },
            )?;
            let row = idx(lrows[s], c)?;
            if row < j || row >= n || prior.is_some_and(|v| v >= row) {
                return Err(c.identity());
            }
            prior = Some(row);
            c.complete(Counter::LRowsVerified);
        }
    }
    Ok(())
}
pub(crate) fn incidence_count<W: IndexWord, M: CoreMeter>(
    lptr: &[W],
    lrows: &[W],
    count: &mut [W],
    c: &mut M,
) -> Result<(), M::Error> {
    let n = count.len();
    reset_words(c, count, W::ZERO)?;
    for j in 0..n {
        c.charge(G::IncCountCol, col(j))?;
        for s in idx(lptr[j], c)? + 1..idx(lptr[j + 1], c)? {
            c.charge(
                G::IncCountSlot,
                Co {
                    col: Some(j as u64),
                    slot: Some(s as u64),
                    ..Co::default()
                },
            )?;
            let i = idx(lrows[s], c)?;
            if i <= j || i >= n {
                return Err(c.identity());
            }
            count[i] = count[i].checked_add(W::ONE).ok_or_else(|| c.overflow())?;
            c.complete(Counter::IncCounts);
        }
    }
    Ok(())
}
pub(crate) fn incidence_prefix<W: IndexWord, M: CoreMeter>(
    ptr: &mut impl AppendWords<W>,
    count: &[W],
    off: usize,
    c: &mut M,
) -> Result<(), M::Error> {
    let n = count.len();
    c.charge(G::PrefixInitial, word(0))?;
    append(ptr, W::ZERO, c)?;
    for j in 0..n {
        c.charge(G::IncPrefix, col(j))?;
        let end = ptr.words()[j]
            .checked_add(count[j])
            .ok_or_else(|| c.overflow())?;
        if idx(end, c)? > off {
            return Err(c.identity());
        }
        append(ptr, end, c)?;
    }
    if idx(ptr.words()[n], c)? != off {
        return Err(c.identity());
    }
    Ok(())
}
pub(crate) fn incidence_emit_verify<W: IndexWord, M: CoreMeter>(
    lptr: &[W],
    lrows: &[W],
    ptr: &[W],
    pairs: &mut impl PairStore<W>,
    count: &mut [W],
    off: usize,
    c: &mut M,
) -> Result<(), M::Error> {
    let n = count.len();
    for s in 0..off {
        c.charge(G::InitPair, word(s))?;
        if !pairs.append_pair([W::SENT, W::SENT]) {
            return Err(c.identity());
        }
    }
    for j in 0..n {
        c.charge(G::IncCursorReset, col(j))?;
        count[j] = ptr[j];
    }
    for j in 0..n {
        c.charge(G::IncEmitCol, col(j))?;
        for s in idx(lptr[j], c)? + 1..idx(lptr[j + 1], c)? {
            c.charge(
                G::IncEmitSlot,
                Co {
                    col: Some(j as u64),
                    slot: Some(s as u64),
                    ..Co::default()
                },
            )?;
            let i = idx(lrows[s], c)?;
            if i <= j || i >= n {
                return Err(c.identity());
            }
            let dst = idx(count[i], c)?;
            if dst >= idx(ptr[i + 1], c)? || dst >= pairs.len_pairs() {
                return Err(c.identity());
            }
            let next = count[i].checked_add(W::ONE).ok_or_else(|| c.overflow())?;
            pairs.set_pair(dst, [index_word(j, c)?, index_word(s, c)?]);
            count[i] = next;
            c.complete(Counter::IncWrites);
        }
    }
    for i in 0..n {
        c.charge(
            G::IncRowVerify,
            Co {
                row: Some(i as u64),
                ..Co::default()
            },
        )?;
        let (lo, hi) = (idx(ptr[i], c)?, idx(ptr[i + 1], c)?);
        if lo > hi || hi > pairs.len_pairs() || idx(count[i], c)? != hi {
            return Err(c.identity());
        }
        let mut prior = None;
        for s in lo..hi {
            c.charge(
                G::IncPairVerify,
                Co {
                    row: Some(i as u64),
                    slot: Some(s as u64),
                    ..Co::default()
                },
            )?;
            let [j, k] = pairs.pair(s);
            let (j, k) = (idx(j, c)?, idx(k, c)?);
            if j >= i
                || prior.is_some_and(|v| v >= j)
                || k <= idx(lptr[j], c)?
                || k >= idx(lptr[j + 1], c)?
                || idx(lrows[k], c)? != i
            {
                return Err(c.identity());
            }
            prior = Some(j);
            c.complete(Counter::IncPairsVerified);
        }
    }
    if c.completed(Counter::IncCounts) != off as u64
        || c.completed(Counter::IncWrites) != off as u64
        || c.completed(Counter::IncPairsVerified) != off as u64
    {
        return Err(c.identity());
    }
    Ok(())
}

// Additional fixed logical role proof: the generic borrowed source/order,
// mode, count ticket and accumulator now coexist with the old wrappers.
pub(crate) const LEGACY_EXTRA_ROLE_BYTES: usize = std::mem::size_of::<Structure<'static>>()
    + std::mem::size_of::<Order<'static>>()
    + std::mem::size_of::<ReachMode<'static, u32>>()
    + 3 * std::mem::size_of::<u64>()
    + 4 * std::mem::size_of::<&mut Vec<u32>>();
#[cfg(test)]
#[path = "width_tests.rs"]
mod width_tests;

#[cfg(test)]
#[path = "s2a_v_width_tests.rs"]
mod s2a_v_width_tests;
