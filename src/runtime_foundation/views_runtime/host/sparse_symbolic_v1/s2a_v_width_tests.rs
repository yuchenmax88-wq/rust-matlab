//! Independent graph corpus, using test-only width adapter; no context admission claim.
use super::*;

struct FixtureMeter {
    complete: [u64; 11],
    f: u64,
    u: u128,
}
impl CoreMeter for FixtureMeter {
    type Error = &'static str;
    type Total = u128;
    type CountTicket = (u64, u128);
    fn begin(&mut self, _: Ph) -> Result<(), Self::Error> {
        Ok(())
    }
    fn charge(&mut self, _: G, _: Co) -> Result<(), Self::Error> {
        Ok(())
    }
    fn identity(&self) -> Self::Error {
        "identity"
    }
    fn overflow(&self) -> Self::Error {
        "overflow"
    }
    fn err(&self, code: &'static str) -> Self::Error {
        code
    }
    fn bad_permutation(&mut self, _: u64) -> Self::Error {
        "permutation"
    }
    fn complete(&mut self, field: Counter) {
        self.complete[field as usize] += 1;
    }
    fn completed(&self, field: Counter) -> u64 {
        self.complete[field as usize]
    }
    fn start_count(&mut self, n: u64) {
        self.f = n;
    }
    fn counted_fill(&self) -> u64 {
        self.f
    }
    fn prepare_count_unique(&mut self) -> Result<Self::CountTicket, Self::Error> {
        Ok((self.f.checked_add(1).ok_or("overflow")?, self.u))
    }
    fn prepare_count_math(
        &mut self,
        ticket: Self::CountTicket,
        old_count: u64,
    ) -> Result<Self::CountTicket, Self::Error> {
        Ok((
            ticket.0,
            ticket
                .1
                .checked_add(u128::from(old_count))
                .ok_or("overflow")?,
        ))
    }
    fn commit_count_unique(&mut self, ticket: Self::CountTicket) {
        (self.f, self.u) = ticket;
        self.complete(Counter::CountUnique);
    }
}
/// Flattened pair writer exists only for this test. Production context uses
/// its real admitted fixed-role storage in a separate stage.
struct FlatPairs<W>(Vec<W>);
impl<W: IndexWord> PairStore<W> for FlatPairs<W> {
    fn len_pairs(&self) -> usize {
        self.0.len() / 2
    }
    fn append_pair(&mut self, pair: [W; 2]) -> bool {
        if self.0.capacity() - self.0.len() < 2 {
            return false;
        }
        self.0.extend(pair);
        true
    }
    fn set_pair(&mut self, index: usize, pair: [W; 2]) {
        self.0[2 * index..2 * index + 2].copy_from_slice(&pair);
    }
    fn pair(&self, index: usize) -> [W; 2] {
        [self.0[index * 2], self.0[index * 2 + 1]]
    }
}
fn words<W: IndexWord>(v: &[W]) -> Vec<u64> {
    v.iter().copied().map(IndexWord::to_u64).collect()
}
struct Case {
    n: usize,
    ptr: &'static [u64],
    rows: &'static [u64],
    order: Option<&'static [u64]>,
    f: usize,
    u: u128,
    p: &'static [u64],
    q: &'static [u64],
    parent: &'static [u64],
    lp: &'static [u64],
    lr: &'static [u64],
    ip: &'static [u64],
    pairs: &'static [u64],
    label: &'static str,
}
fn run_wide(c: &Case) {
    let s = Structure {
        ptr: c.ptr,
        rows: c.rows,
    };
    let order = match c.order {
        Some(p) => Order::U64(p),
        None => Order::Natural,
    };
    let mut meter = FixtureMeter {
        complete: [0; 11],
        f: 0,
        u: 0,
    };
    let (mut p, mut q, mut par, mut ancestor) = (
        Vec::<u64>::with_capacity(c.n),
        Vec::with_capacity(c.n),
        Vec::with_capacity(c.n),
        Vec::with_capacity(c.n),
    );
    symmetry(s, c.n, &mut meter).unwrap();
    permutation(order, c.n, &mut p, &mut q, &mut meter).unwrap();
    tree(s, &p, &q, &mut par, &mut ancestor, &mut meter).unwrap();
    assert_eq!(words(&par), c.parent, "{}", c.label);
    drop(ancestor);
    let mut mark = Vec::with_capacity(c.n);
    let mut counts = Vec::with_capacity(c.n);
    let u = count(s, &p, &q, &par, &mut mark, &mut counts, &mut meter).unwrap();
    assert_eq!((meter.f, u, meter.u), (c.f as u64, c.u, c.u), "{}", c.label);
    let mut lptr = Vec::with_capacity(c.n + 1);
    let mut lrows = Vec::with_capacity(c.f);
    emit_prefix_diag(
        c.n,
        c.f,
        &mut lptr,
        &mut lrows,
        &mut mark,
        &mut counts,
        &mut meter,
    )
    .unwrap();
    emit_reach_finish(
        s,
        &p,
        &q,
        &par,
        &mut mark,
        &mut counts,
        &lptr,
        &mut lrows,
        &mut meter,
    )
    .unwrap();
    drop(par);
    drop(mark);
    l_verify(&lptr, &lrows, c.n, &mut meter).unwrap();
    let mut iptr = Vec::with_capacity(c.n + 1);
    let mut pairs = FlatPairs(Vec::with_capacity(2 * (c.f - c.n)));
    incidence_count(&lptr, &lrows, &mut counts, &mut meter).unwrap();
    incidence_prefix(&mut iptr, &counts, c.f - c.n, &mut meter).unwrap();
    incidence_emit_verify(
        &lptr,
        &lrows,
        &iptr,
        &mut pairs,
        &mut counts,
        c.f - c.n,
        &mut meter,
    )
    .unwrap();
    for (got, want) in [
        (p, c.p),
        (q, c.q),
        (lptr, c.lp),
        (lrows, c.lr),
        (iptr, c.ip),
        (pairs.0, c.pairs),
    ] {
        assert_eq!(words(&got), want, "{}", c.label);
    }
}
#[test]
fn independent_s2a_wide_graph_corpus() {
    let cases: &[Case] = include!("s2a_v_wide_table.rs");
    assert_eq!(cases.len(), 27);
    for c in cases {
        run_wide(c);
    }
}
