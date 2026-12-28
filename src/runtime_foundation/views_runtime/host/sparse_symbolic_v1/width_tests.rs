//! Developer-only small width instantiation, not a context admission provider.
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
fn run<W: IndexWord>(order: Order<'_>) {
    let ptr = [0, 4, 6, 8, 10];
    let rows = [0, 1, 2, 3, 0, 1, 0, 2, 0, 3];
    let s = Structure {
        ptr: &ptr,
        rows: &rows,
    };
    let mut meter = FixtureMeter {
        complete: [0; 11],
        f: 0,
        u: 0,
    };
    let (mut p, mut q, mut par, mut ancestor) = (
        Vec::<W>::with_capacity(4),
        Vec::with_capacity(4),
        Vec::with_capacity(4),
        Vec::with_capacity(4),
    );
    symmetry(s, 4, &mut meter).unwrap();
    permutation(order, 4, &mut p, &mut q, &mut meter).unwrap();
    tree(s, &p, &q, &mut par, &mut ancestor, &mut meter).unwrap();
    drop(ancestor);
    let mut mark = Vec::with_capacity(4);
    let mut counts = Vec::with_capacity(4);
    let u = count(s, &p, &q, &par, &mut mark, &mut counts, &mut meter).unwrap();
    assert_eq!((meter.f, u, meter.u), (8, 5, 5));
    let mut lptr = Vec::with_capacity(5);
    let mut lrows = Vec::with_capacity(8);
    emit_prefix_diag(
        4,
        8,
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
    l_verify(&lptr, &lrows, 4, &mut meter).unwrap();
    let mut iptr = Vec::with_capacity(5);
    let mut pairs = FlatPairs(Vec::with_capacity(8));
    incidence_count(&lptr, &lrows, &mut counts, &mut meter).unwrap();
    incidence_prefix(&mut iptr, &counts, 4, &mut meter).unwrap();
    incidence_emit_verify(&lptr, &lrows, &iptr, &mut pairs, &mut counts, 4, &mut meter).unwrap();
    assert_eq!(words(&p), [2, 0, 3, 1]);
    assert_eq!(words(&q), [1, 3, 0, 2]);
    assert_eq!(words(&lptr), [0, 2, 5, 7, 8]);
    assert_eq!(words(&lrows), [0, 1, 1, 2, 3, 2, 3, 3]);
    assert_eq!(words(&iptr), [0, 0, 1, 2, 4]);
    assert_eq!(words(&pairs.0), [0, 1, 1, 3, 1, 4, 2, 6]);
    assert_eq!(meter.complete, [6, 4, 4, 4, 4, 4, 4, 8, 4, 4, 4]);
}
#[test]
fn both_test_widths_use_one_shared_traversal() {
    run::<u32>(Order::U32(&[2, 0, 3, 1]));
    run::<u64>(Order::U64(&[2, 0, 3, 1]));
}
