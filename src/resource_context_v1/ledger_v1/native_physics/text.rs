//! Bounded single-pass authored text ingress into the actual native owners.
use super::*;
mod event_plan;
mod timed_plan;
use crate::{physics::NativeMnaDeviceKind as Kind, units::ordinary_atom_scale};
#[cfg(test)]
pub(in crate::resource_context_v1::ledger_v1) use event_plan::TEST_NATIVE_PHYSICS_EVENT_PLAN_CONTEXT_PROBE;
pub use event_plan::*;
#[cfg(test)]
pub(in crate::resource_context_v1::ledger_v1) use timed_plan::TEST_NATIVE_PHYSICS_TIMED_PLAN_CONTEXT_PROBE;
pub use timed_plan::*;

// Parsing and owner initialization use only the errors they can actually
// produce. Do not carry an unrelated, large trajectory error on every token
// or scalar return. Widen once at the real host section/header boundary.
enum TextError {
    Ledger { error: E },
    FileIo { offset: u64 },
    FileFormat { offset: u64 },
    TextSyntax { offset: u64 },
    TextNumber { offset: u64 },
    TextUnit { offset: u64 },
    TextCount { offset: u64 },
    Invariant,
}
impl From<TextError> for SimpleCause {
    fn from(error: TextError) -> Self {
        match error {
            TextError::Ledger { error } => Self::Ledger { error },
            TextError::FileIo { offset } => Self::FileIo { offset },
            TextError::FileFormat { offset } => Self::FileFormat { offset },
            TextError::TextSyntax { offset } => Self::TextSyntax { offset },
            TextError::TextNumber { offset } => Self::TextNumber { offset },
            TextError::TextUnit { offset } => Self::TextUnit { offset },
            TextError::TextCount { offset } => Self::TextCount { offset },
            TextError::Invariant => Self::Invariant,
        }
    }
}
type Parse<T> = Result<T, TextError>;
fn ledger(error: E) -> TextError {
    TextError::Ledger { error }
}
fn pay(job: &JobBudgetV1, cancel: &AtomicBool, work: u128) -> Parse<()> {
    job.debit_work(work, cancel).map_err(ledger)?;
    check_cancel(cancel).map_err(ledger)
}
#[derive(Clone, Copy)]
enum TokenRole {
    Named,
    Number,
    Unit,
    Count,
}
impl TokenRole {
    fn error(self, offset: u64) -> TextError {
        match self {
            Self::Named => TextError::TextSyntax { offset },
            Self::Number => TextError::TextNumber { offset },
            Self::Unit => TextError::TextUnit { offset },
            Self::Count => TextError::TextCount { offset },
        }
    }
}
struct Token {
    bytes: [u8; 96],
    len: usize,
    offset: u64,
}
impl Token {
    fn raw(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
    fn marker(&self) -> bool {
        self.raw().starts_with(b"[")
    }
    fn unsigned(&self, role: TokenRole) -> Parse<u64> {
        let mut n = 0u64;
        for &b in self.raw() {
            if !b.is_ascii_digit() {
                return Err(role.error(self.offset));
            }
            n = n
                .checked_mul(10)
                .and_then(|n| n.checked_add(u64::from(b - b'0')))
                .ok_or_else(|| role.error(self.offset))?;
        }
        Ok(n)
    }
    fn decimal(self) -> Parse<f64> {
        let bad = || TextError::TextNumber {
            offset: self.offset,
        };
        let raw = self.raw();
        let mut i = 0;
        if raw.first().is_some_and(|b| matches!(b, b'+' | b'-')) {
            i += 1;
        }
        let mut any = false;
        let mut dot = false;
        let mut nonzero = false;
        while let Some(&b) = raw.get(i) {
            if b.is_ascii_digit() {
                any = true;
                nonzero |= b != b'0';
            } else if b == b'.' && !dot {
                dot = true;
            } else {
                break;
            }
            i += 1;
        }
        if !any {
            return Err(bad());
        }
        if raw.get(i).is_some_and(|b| matches!(b, b'e' | b'E')) {
            i += 1;
            if raw.get(i).is_some_and(|b| matches!(b, b'+' | b'-')) {
                i += 1;
            }
            let start = i;
            while raw.get(i).is_some_and(u8::is_ascii_digit) {
                i += 1;
            }
            if i == start {
                return Err(bad());
            }
        }
        if i != raw.len() {
            return Err(bad());
        }
        let x = std::str::from_utf8(raw)
            .map_err(|_| bad())?
            .parse::<f64>()
            .map_err(|_| bad())?;
        if !x.is_finite() || (nonzero && x == 0.) {
            return Err(bad());
        }
        Ok(x)
    }
}
pub(super) struct TextCursor {
    file: File,
    actual: u64,
    next: u64,
    physical: u64,
    raw: [u8; 2048],
    at: usize,
    end: usize,
    comment: bool,
}
fn separator(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\r' | b'\n')
}
impl TextCursor {
    fn refill(&mut self, job: &JobBudgetV1, stage: S, cancel: &AtomicBool) -> Parse<()> {
        let offset = self.physical;
        let bytes = (self.actual - offset).min(self.raw.len() as u64);
        #[cfg(test)]
        checkpoint(TestPoint::NativePhysicsTextBeforeRefill {
            stage,
            offset,
            bytes,
        });
        let _ = stage;
        job.debit_ingress(2 * u128::from(bytes), bytes, cancel)
            .map_err(ledger)?;
        #[cfg(test)]
        checkpoint(TestPoint::NativePhysicsTextAfterRefillAuthorization {
            stage,
            offset,
            bytes,
        });
        self.at = 0;
        self.end = 0;
        while self.end < bytes as usize {
            check_cancel(cancel).map_err(ledger)?;
            let read = self.file.read(&mut self.raw[self.end..bytes as usize]);
            check_cancel(cancel).map_err(ledger)?;
            let n = read.map_err(|_| TextError::FileIo {
                offset: self.physical,
            })?;
            if n == 0 {
                return Err(TextError::FileFormat {
                    offset: self.physical,
                });
            }
            self.end += n;
            self.physical += n as u64;
        }
        Ok(())
    }
    fn byte(
        &mut self,
        job: &JobBudgetV1,
        stage: S,
        cancel: &AtomicBool,
    ) -> Parse<Option<(u64, u8)>> {
        if self.next == self.actual {
            return Ok(None);
        }
        if self.at == self.end {
            self.refill(job, stage, cancel)?;
        }
        let b = self.raw[self.at];
        let offset = self.next;
        self.next += 1;
        self.at += 1;
        Ok(Some((offset, b)))
    }
    fn significant(
        &mut self,
        job: &JobBudgetV1,
        stage: S,
        cancel: &AtomicBool,
    ) -> Parse<Option<(u64, u8)>> {
        while let Some((offset, b)) = self.byte(job, stage, cancel)? {
            if self.comment {
                if b == b'\n' {
                    self.comment = false;
                }
                continue;
            }
            if b == b'#' {
                self.comment = true;
                continue;
            }
            if !separator(b) {
                return Ok(Some((offset, b)));
            }
        }
        Ok(None)
    }
    fn token(&mut self, job: &JobBudgetV1, stage: S, cancel: &AtomicBool) -> Parse<Option<Token>> {
        let Some((offset, b)) = self.significant(job, stage, cancel)? else {
            return Ok(None);
        };
        let mut t = Token {
            bytes: [0; 96],
            len: 1,
            offset,
        };
        t.bytes[0] = b;
        while let Some((at, b)) = self.byte(job, stage, cancel)? {
            if b == b'#' {
                self.comment = true;
                break;
            }
            if separator(b) {
                break;
            }
            if t.len == t.bytes.len() {
                return Err(TextError::TextSyntax { offset: at });
            }
            t.bytes[t.len] = b;
            t.len += 1;
        }
        Ok(Some(t))
    }
    fn required(
        &mut self,
        job: &JobBudgetV1,
        stage: S,
        role: TokenRole,
        cancel: &AtomicBool,
    ) -> Parse<Token> {
        self.token(job, stage, cancel)?.ok_or_else(|| {
            if stage == S::Parameters {
                TextError::TextCount {
                    offset: self.actual,
                }
            } else {
                role.error(self.actual)
            }
        })
    }
    fn authorize(
        t: &Token,
        job: &JobBudgetV1,
        stage: S,
        work: u128,
        cancel: &AtomicBool,
    ) -> Parse<()> {
        pay(job, cancel, work)?;
        if stage == S::Parameters && t.marker() {
            return Err(TextError::TextCount { offset: t.offset });
        }
        Ok(())
    }
    fn named(&mut self, job: &JobBudgetV1, stage: S, cancel: &AtomicBool) -> Parse<Token> {
        let t = self.required(job, stage, TokenRole::Named, cancel)?;
        // Section markers intentionally are not parameter fields.
        pay(job, cancel, 32)?;
        Ok(t)
    }
    fn marker(
        &mut self,
        job: &JobBudgetV1,
        stage: S,
        want: &[u8],
        cancel: &AtomicBool,
    ) -> Parse<()> {
        let t = self
            .token(job, stage, cancel)?
            .ok_or(TextError::TextSyntax {
                offset: self.actual,
            })?;
        pay(job, cancel, 32)?;
        if t.raw() != want {
            return Err(TextError::TextSyntax { offset: t.offset });
        }
        Ok(())
    }
    fn unsigned(
        &mut self,
        job: &JobBudgetV1,
        stage: S,
        role: TokenRole,
        cancel: &AtomicBool,
    ) -> Parse<(u64, u64)> {
        let t = self.required(job, stage, role, cancel)?;
        Self::authorize(&t, job, stage, 32, cancel)?;
        Ok((t.unsigned(role)?, t.offset))
    }
    fn quantity(
        &mut self,
        t: Token,
        job: &JobBudgetV1,
        stage: S,
        want: &str,
        cancel: &AtomicBool,
    ) -> Parse<f64> {
        Self::authorize(&t, job, stage, 256, cancel)?;
        let x = t.decimal()?;
        let u = self.required(job, stage, TokenRole::Unit, cancel)?;
        Self::authorize(&u, job, stage, 256, cancel)?;
        let bad = || TextError::TextUnit { offset: u.offset };
        let scale = if want == "1" {
            // Unity is a separate AtomKind in the ordinary unit parser.
            // Our controlled voltage gain accepts its one canonical token.
            if u.raw() != b"1" {
                return Err(bad());
            }
            1.
        } else {
            ordinary_atom_scale(std::str::from_utf8(u.raw()).map_err(|_| bad())?, want)
                .ok_or_else(bad)?
        };
        let y = if scale == 1. { x } else { x * scale };
        if !y.is_finite() || (x != 0. && y == 0.) {
            return Err(bad());
        }
        Ok(y)
    }
    fn terminal(&mut self, job: &JobBudgetV1, nodes: u64, cancel: &AtomicBool) -> Parse<u64> {
        let t = self.required(job, S::Topology, TokenRole::Number, cancel)?;
        pay(job, cancel, 32)?;
        if t.raw() == b"gnd" {
            Ok(nodes)
        } else {
            t.unsigned(TokenRole::Number)
        }
    }
    fn branch_ordinal(&mut self, job: &JobBudgetV1, cancel: &AtomicBool) -> Parse<u64> {
        let t = self.required(job, S::Topology, TokenRole::Number, cancel)?;
        pay(job, cancel, 32)?;
        let bad = || TextError::TextNumber { offset: t.offset };
        let raw = t.raw().strip_prefix(b"b").ok_or_else(bad)?;
        if raw.is_empty() || (raw.len() > 1 && raw[0] == b'0') {
            return Err(bad());
        }
        let mut n = 0u64;
        for &b in raw {
            if !b.is_ascii_digit() {
                return Err(bad());
            }
            n = n
                .checked_mul(10)
                .and_then(|q| q.checked_add(u64::from(b - b'0')))
                .ok_or_else(bad)?;
        }
        Ok(n)
    }
    fn eof(&mut self, job: &JobBudgetV1, cancel: &AtomicBool) -> Parse<()> {
        self.marker(job, S::Guess, b"[end]", cancel)?;
        if let Some((offset, _)) = self.significant(job, S::Guess, cancel)? {
            return Err(TextError::TextSyntax { offset });
        }
        let offset = self.actual;
        #[cfg(test)]
        checkpoint(TestPoint::NativePhysicsTextBeforeEof { offset });
        job.debit_work(1, cancel).map_err(ledger)?;
        #[cfg(test)]
        checkpoint(TestPoint::NativePhysicsTextAfterEofAuthorization { offset });
        check_cancel(cancel).map_err(ledger)?;
        let read = self.file.read(&mut [0u8; 1]);
        check_cancel(cancel).map_err(ledger)?;
        let n = read.map_err(|_| TextError::FileIo { offset })?;
        if n != 0 {
            return Err(TextError::FileFormat { offset });
        }
        Ok(())
    }
}
fn push<T>(
    out: &mut Vec<T>,
    n: u64,
    value: T,
    job: &JobBudgetV1,
    cancel: &AtomicBool,
) -> Parse<()> {
    if out.len() as u64 >= n {
        return Err(TextError::Invariant);
    }
    pay(job, cancel, 1)?;
    out.push(value);
    Ok(())
}
fn tag(
    records: &PinnedU64V1<'_>,
    record: u64,
    offset: u64,
    job: &JobBudgetV1,
    cancel: &AtomicBool,
) -> Parse<Kind> {
    tag_profile::<false>(records, record, offset, job, cancel)
}
fn tag_profile<const TIMED: bool>(
    records: &PinnedU64V1<'_>,
    record: u64,
    offset: u64,
    job: &JobBudgetV1,
    cancel: &AtomicBool,
) -> Parse<Kind> {
    let index = usize::try_from(record)
        .ok()
        .and_then(|x| x.checked_mul(5))
        .ok_or(TextError::TextCount { offset })?;
    pay(job, cancel, 16)?;
    let raw = *records
        .as_slice()
        .get(index)
        .ok_or(TextError::TextCount { offset })?;
    Kind::from_tag(raw)
        .filter(|&kind| TIMED || kind != Kind::Conductance)
        .ok_or(TextError::TextCount { offset })
}
fn parameter_units(kind: Kind) -> (&'static str, Option<&'static str>) {
    match kind {
        Kind::Resistor => ("ohm", None),
        Kind::Voltage => ("V", None),
        Kind::Current => ("A", None),
        Kind::Vccs | Kind::Conductance => ("S", None),
        Kind::Vcvs | Kind::Cccs => ("1", None),
        Kind::Ccvs => ("ohm", None),
        Kind::Capacitor => ("F", Some("V")),
        Kind::Inductor => ("H", Some("A")),
        Kind::Diode => ("A", Some("V")),
    }
}
struct U64Initializer<'a, const TIMED: bool = false> {
    cursor: &'a mut TextCursor,
    stage: S,
    nodes: u64,
}
impl<const TIMED: bool> NativeInitializer for U64Initializer<'_, TIMED> {
    type Element = u64;
    type Failure = TextError;
    fn ledger(e: E) -> TextError {
        ledger(e)
    }
    fn initialize(
        self,
        job: &JobBudgetV1,
        out: &mut Vec<u64>,
        n: u64,
        _: u64,
        cancel: &AtomicBool,
    ) -> Parse<()> {
        let c = self.cursor;
        match self.stage {
            S::Topology => {
                for _ in 0..n / 5 {
                    let t = c.named(job, S::Topology, cancel)?;
                    let k = match t.raw() {
                        b"R" => 0,
                        b"V" => 1,
                        b"I" => 2,
                        b"VCCS" => 3,
                        b"C" => 4,
                        b"L" => 5,
                        b"D" => 6,
                        b"VCVS" => 7,
                        b"CCCS" => 8,
                        b"CCVS" => 9,
                        b"G" if TIMED => 10,
                        _ => return Err(TextError::TextSyntax { offset: t.offset }),
                    };
                    let kind = Kind::from_tag(k).ok_or(TextError::Invariant)?;
                    push(out, n, k, job, cancel)?;
                    for _ in 0..2 {
                        push(out, n, c.terminal(job, self.nodes, cancel)?, job, cancel)?;
                    }
                    if kind.has_branch_sense() {
                        push(out, n, c.branch_ordinal(job, cancel)?, job, cancel)?;
                        push(out, n, u64::MAX, job, cancel)?;
                    } else {
                        for _ in 0..2 {
                            let value = if kind.has_sense() {
                                c.terminal(job, self.nodes, cancel)?
                            } else {
                                u64::MAX
                            };
                            push(out, n, value, job, cancel)?;
                        }
                    }
                }
            }
            S::Ordinals => {
                for _ in 0..n {
                    let (v, _) = c.unsigned(job, self.stage, TokenRole::Number, cancel)?;
                    push(out, n, v, job, cancel)?;
                }
            }
            S::Methods => {
                for _ in 0..n {
                    let t = c.named(job, self.stage, cancel)?;
                    let m = match t.raw() {
                        b"Initial" => 0,
                        b"BE" => 1,
                        b"BDF2" => 2,
                        b"Event" if TIMED => 3,
                        _ => return Err(TextError::TextSyntax { offset: t.offset }),
                    };
                    push(out, n, m, job, cancel)?;
                }
            }
            _ => return Err(TextError::Invariant),
        }
        if out.len() as u64 != n {
            return Err(TextError::Invariant);
        }
        Ok(())
    }
}
struct F64Initializer<'a, 'j, const END: bool = true, const TIMED: bool = false> {
    cursor: &'a mut TextCursor,
    stage: S,
    nodes: u64,
    records: Option<&'a PinnedU64V1<'j>>,
    ordinals: Option<&'a PinnedU64V1<'j>>,
}
impl<const END: bool, const TIMED: bool> NativeInitializer for F64Initializer<'_, '_, END, TIMED> {
    type Element = f64;
    type Failure = TextError;
    fn ledger(e: E) -> TextError {
        ledger(e)
    }
    fn initialize(
        self,
        job: &JobBudgetV1,
        out: &mut Vec<f64>,
        n: u64,
        _: u64,
        cancel: &AtomicBool,
    ) -> Parse<()> {
        let c = self.cursor;
        if self.stage == S::Parameters {
            let records = self.records.ok_or(TextError::Invariant)?;
            for i in 0..records.as_slice().len() as u64 / 5 {
                let kind = if TIMED {
                    tag_profile::<true>(records, i, c.next, job, cancel)?
                } else {
                    tag(records, i, c.next, job, cancel)?
                };
                let (ordinal, offset) = c.unsigned(job, self.stage, TokenRole::Number, cancel)?;
                if ordinal != i || kind.parameter_arity() as u64 > n - out.len() as u64 {
                    return Err(TextError::TextCount { offset });
                }
                let (u, v) = parameter_units(kind);
                for want in [Some(u), v].into_iter().flatten() {
                    let t = c.required(job, self.stage, TokenRole::Number, cancel)?;
                    let x = c.quantity(t, job, self.stage, want, cancel)?;
                    push(out, n, x, job, cancel)?;
                }
            }
            if out.len() as u64 != n {
                let offset = match c.token(job, self.stage, cancel)? {
                    Some(t) => {
                        pay(job, cancel, 32)?;
                        t.offset
                    }
                    None => c.actual,
                };
                return Err(TextError::TextCount { offset });
            }
        } else {
            for i in 0..n {
                let t = c.required(job, self.stage, TokenRole::Number, cancel)?;
                let want = match self.stage {
                    S::Knots | S::Targets => "s",
                    S::Guess => {
                        if i < self.nodes {
                            "V"
                        } else {
                            "A"
                        }
                    }
                    S::Table => {
                        let records = self.records.ok_or(TextError::Invariant)?;
                        let ordinals = self.ordinals.ok_or(TextError::Invariant)?;
                        let bad = || TextError::TextCount { offset: t.offset };
                        pay(job, cancel, 16)?;
                        let k = (i as usize)
                            .checked_rem(ordinals.as_slice().len())
                            .ok_or_else(bad)?;
                        let ord = *ordinals.as_slice().get(k).ok_or_else(bad)?;
                        let kind = if TIMED {
                            tag_profile::<true>(records, ord, t.offset, job, cancel)?
                        } else {
                            tag(records, ord, t.offset, job, cancel)?
                        };
                        match kind {
                            Kind::Voltage => "V",
                            Kind::Current => "A",
                            Kind::Conductance if TIMED => "S",
                            _ => return Err(bad()),
                        }
                    }
                    _ => return Err(TextError::Invariant),
                };
                let x = c.quantity(t, job, self.stage, want, cancel)?;
                push(out, n, x, job, cancel)?;
            }
        }
        if out.len() as u64 != n {
            return Err(TextError::Invariant);
        }
        if END && self.stage == S::Guess {
            c.eof(job, cancel)?;
        }
        Ok(())
    }
}
pub(super) fn mark(stage: S) -> &'static [u8] {
    match stage {
        S::Topology => b"[topology]",
        S::Parameters => b"[parameters]",
        S::Ordinals => b"[driven]",
        S::Knots => b"[knots]",
        S::Table => b"[amplitudes]",
        S::Targets => b"[targets]",
        S::Methods => b"[methods]",
        S::Guess => b"[guess]",
        _ => unreachable!("internal section"),
    }
}
fn failed(stage: S, cause: TextError) -> IngressFailure {
    ingress_failure(stage, cause.into())
}
impl Carrier for TextCursor {
    const FORMAT: &'static str = "NVMNATEXT1";
    const ADAPTIVE_FORMAT: AdaptiveInputFormat = AdaptiveInputFormat::Text;
    fn context(
        options: NativePhysicsOptionsV1,
        cancel: &AtomicBool,
    ) -> R<(ResourceContextV1, NativeMnaDrivenScheduledPermitV1)> {
        group_native::create_native_physics_text_scheduled_context_v1(
            ResourceRequestV1::ExplicitV1(options.limits),
            options.slots,
            cancel,
        )
    }
    fn new(file: File, actual: u64) -> Self {
        Self {
            file,
            actual,
            next: 0,
            physical: 0,
            raw: [0; 2048],
            at: 0,
            end: 0,
            comment: false,
        }
    }
    fn header(
        &mut self,
        job: &JobBudgetV1,
        cancel: &AtomicBool,
        layout: DeckLayout,
    ) -> IngressRun<DeckHeader> {
        let marker = match layout {
            DeckLayout::Scheduled => b"NVMNATEXT1",
            DeckLayout::Adaptive => b"NVMNATEXT2",
        };
        self.header_profile(job, cancel, layout, marker)
    }
    fn u64s<'j>(
        &mut self,
        job: &'j JobBudgetV1,
        sec: Section,
        stage: S,
        nodes: u64,
        cancel: &AtomicBool,
    ) -> IngressRun<PinnedU64V1<'j>> {
        self.u64s_profile::<false>(job, sec, stage, nodes, cancel)
    }
    #[allow(clippy::too_many_arguments)] // Explicit authentic section context and job.
    fn f64s<'j>(
        &mut self,
        job: &'j JobBudgetV1,
        sec: Section,
        stage: S,
        nodes: u64,
        records: Option<&PinnedU64V1<'j>>,
        ordinals: Option<&PinnedU64V1<'j>>,
        cancel: &AtomicBool,
    ) -> IngressRun<PinnedF64V1<'j>> {
        self.f64s_named::<true>(
            job,
            sec,
            stage,
            mark(stage),
            nodes,
            records,
            ordinals,
            cancel,
        )
    }
}
impl TextCursor {
    pub(super) fn general_adaptive_header(
        &mut self,
        job: &JobBudgetV1,
        cancel: &AtomicBool,
    ) -> IngressRun<DeckHeader> {
        self.header_profile(job, cancel, DeckLayout::Adaptive, b"NVMNATEXT7")
    }
    fn header_profile(
        &mut self,
        job: &JobBudgetV1,
        cancel: &AtomicBool,
        layout: DeckLayout,
        marker: &[u8],
    ) -> IngressRun<DeckHeader> {
        self.marker(job, S::Header, marker, cancel)
            .map_err(|e| failed(S::Header, e))?;
        let parsed = (|| {
            let mut counts = [0u64; 7];
            let mut offsets = [0u64; 7];
            let authored_counts = if layout == DeckLayout::Adaptive { 6 } else { 7 };
            for i in 0..authored_counts {
                (counts[i], offsets[i]) =
                    self.unsigned(job, S::Extent, TokenRole::Count, cancel)?;
            }
            // Only six authored adaptive counts. Slots 5/6 of the shared
            // private geometry are absent; no target/method marker read.
            if layout == DeckLayout::Adaptive {
                counts[6] = counts[5];
                offsets[6] = offsets[5];
                counts[5] = 0;
            }
            let [nodes, devices, params, driven, knots, targets, guess] = counts;
            let bad = |i: usize| TextError::TextCount { offset: offsets[i] };
            if u128::from(nodes) > isize::MAX as u128 {
                return Err(bad(0));
            }
            let records = devices.checked_mul(5).ok_or_else(|| bad(1))?;
            let table = driven.checked_mul(knots).ok_or_else(|| bad(4))?;
            let words = [
                records, params, driven, knots, table, targets, targets, guess,
            ];
            let field = [1, 2, 3, 4, 4, 5, 5, 6];
            let mut sections = [Section {
                offset: 0,
                words: 0,
            }; 8];
            for i in 0..8 {
                if 8 * u128::from(words[i]) > isize::MAX as u128
                    || 8 * u128::from(words[i]) > usize::MAX as u128
                {
                    return Err(bad(field[i]));
                }
                sections[i] = Section {
                    offset: offsets[field[i]],
                    words: words[i],
                };
            }
            Ok(DeckHeader {
                nodes,
                devices,
                sections,
            })
        })();
        parsed.map_err(|e| failed(S::Extent, e))
    }
    pub(super) fn u64s_profile<'j, const TIMED: bool>(
        &mut self,
        job: &'j JobBudgetV1,
        sec: Section,
        stage: S,
        nodes: u64,
        cancel: &AtomicBool,
    ) -> IngressRun<PinnedU64V1<'j>> {
        self.marker(job, stage, mark(stage), cancel)
            .map_err(|e| failed(stage, e))?;
        let out = job
            .allocate_transaction(
                sec.words,
                sec.words * 8,
                u128::from(sec.words),
                U64Initializer::<TIMED> {
                    cursor: self,
                    stage,
                    nodes,
                },
                cancel,
                &mut None,
            )
            .map_err(|e| failed(stage, e))?;
        let pin = PinnedU64V1 {
            job,
            key: out.key,
            owner: TrackedU64V1 { inner: out.owner },
        };
        #[cfg(test)]
        checkpoint(TestPoint::NativePhysicsTextSectionCommitted {
            stage,
            owner: pin.owner_id(),
            capacity_bytes: pin.capacity_bytes(),
        });
        Ok(pin)
    }
    #[allow(clippy::too_many_arguments)] // Explicit authentic section context and job.
    fn f64s_named<'j, const END: bool>(
        &mut self,
        job: &'j JobBudgetV1,
        sec: Section,
        stage: S,
        marker: &[u8],
        nodes: u64,
        records: Option<&PinnedU64V1<'j>>,
        ordinals: Option<&PinnedU64V1<'j>>,
        cancel: &AtomicBool,
    ) -> IngressRun<PinnedF64V1<'j>> {
        self.f64s_named_profile::<END, false>(
            job, sec, stage, marker, nodes, records, ordinals, cancel,
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn f64s_named_profile<'j, const END: bool, const TIMED: bool>(
        &mut self,
        job: &'j JobBudgetV1,
        sec: Section,
        stage: S,
        marker: &[u8],
        nodes: u64,
        records: Option<&PinnedU64V1<'j>>,
        ordinals: Option<&PinnedU64V1<'j>>,
        cancel: &AtomicBool,
    ) -> IngressRun<PinnedF64V1<'j>> {
        self.marker(job, stage, marker, cancel)
            .map_err(|e| failed(stage, e))?;
        let out = job
            .allocate_transaction(
                sec.words,
                sec.words * 8,
                u128::from(sec.words),
                F64Initializer::<END, TIMED> {
                    cursor: self,
                    stage,
                    nodes,
                    records,
                    ordinals,
                },
                cancel,
                &mut None,
            )
            .map_err(|e| failed(stage, e))?;
        let pin = PinnedF64V1 {
            job,
            key: out.key,
            owner: TrackedF64V1 { inner: out.owner },
        };
        #[cfg(test)]
        checkpoint(TestPoint::NativePhysicsTextSectionCommitted {
            stage,
            owner: pin.owner_id(),
            capacity_bytes: pin.capacity_bytes(),
        });
        Ok(pin)
    }
}
// Actual retained source handles, bounded token, parse work state and
// allocation transaction records. Text ownership never retains a parsed file.
pub(super) const TEXT_HEADER_ROLE: usize = size_of::<TextCursor>()
    + size_of::<Token>()
    + size_of::<[u64; 7]>() * 2
    + size_of::<[u64; 8]>()
    + size_of::<[usize; 8]>()
    + size_of::<DeckHeader>()
    + size_of::<Parse<Option<Token>>>()
    + size_of::<IngressRun<DeckHeader>>()
    + size_of::<TextError>()
    + size_of::<std::io::Result<usize>>()
    + size_of::<SimpleCause>();
pub(super) const TEXT_INGRESS_ROLE: usize = size_of::<TextCursor>()
    + host_max([size_of::<U64Initializer>(), size_of::<F64Initializer>()])
    + F64_NATIVE_ROLE_BYTES_V1
    + size_of::<Token>()
    + size_of::<[usize; 8]>()
    + size_of::<[u64; 8]>()
    + size_of::<[bool; 4]>()
    + size_of::<crate::units::Dimension>() * 2
    + size_of::<[&str; 3]>()
    + size_of::<Kind>()
    + size_of::<TextError>()
    + size_of::<std::io::Result<usize>>()
    + size_of::<SimpleCause>()
    + host_max([
        size_of::<NativeAllocation<u64>>(),
        size_of::<NativeAllocation<f64>>(),
    ])
    + host_max([size_of::<PinnedU64V1>(), size_of::<PinnedF64V1>()])
    + size_of::<Option<u64>>()
    + size_of::<Parse<Option<Token>>>()
    + host_max([
        size_of::<IngressRun<PinnedU64V1>>(),
        size_of::<IngressRun<PinnedF64V1>>(),
    ]);
