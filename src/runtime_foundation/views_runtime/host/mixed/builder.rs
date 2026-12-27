//! C7a1: bounded consuming typed draft, exact ordinary source tape and request ID.
//! Entire module is private to the test-only mixed host proof. No execution.
use super::*;

type C7Result<T> = Result<T, C7Failure>;
const MAX_TAPE: usize = 4096;
#[derive(Debug, PartialEq, Eq)]
pub(super) struct C7Failure {
    pub(super) failure: Failure,
    pub(super) origin: Option<MappedSpan>,
}
fn refusal(kind: &'static str) -> C7Failure {
    C7Failure {
        failure: err(kind, ROOT),
        origin: None,
    }
}
fn require(ok: bool, kind: &'static str) -> C7Result<()> {
    if ok { Ok(()) } else { Err(refusal(kind)) }
}
fn add(a: usize, b: usize) -> C7Result<usize> {
    a.checked_add(b).ok_or_else(|| refusal("C7_LIMIT"))
}
fn name(s: &str) -> C7Result<()> {
    require(crate::identifier(s), "C7_PROFILE")
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct DraftStats {
    blocks: usize,
    edges: usize,
    depth: usize,
    loops: usize,
    ifs: usize,
    calls: usize,
}
impl DraftStats {
    fn simple() -> Self {
        Self {
            blocks: 1,
            edges: 1,
            ..Self::default()
        }
    }
    fn bounded(self) -> C7Result<Self> {
        require(
            self.blocks <= MAX_BLOCKS && self.edges <= MAX_EDGES && self.depth <= 4,
            "C7_LIMIT",
        )?;
        Ok(self)
    }
    fn partial_profile(self) -> C7Result<Self> {
        require(
            self.loops <= 1 && self.ifs <= 1 && self.calls <= 1,
            "C7_PROFILE",
        )?;
        Ok(self)
    }
    fn combine(self, other: Self) -> C7Result<Self> {
        Self {
            blocks: add(self.blocks, other.blocks)?,
            edges: add(self.edges, other.edges)?,
            depth: self.depth.max(other.depth),
            loops: add(self.loops, other.loops)?,
            ifs: add(self.ifs, other.ifs)?,
            calls: add(self.calls, other.calls)?,
        }
        .bounded()
    }
    fn branch(yes: Self, no: Self) -> C7Result<Self> {
        let arms = yes.combine(no)?;
        Self {
            blocks: add(arms.blocks, 1)?,
            edges: add(arms.edges, 2)?,
            depth: add(arms.depth, 1)?,
            ifs: add(arms.ifs, 1)?,
            ..arms
        }
        .bounded()
    }
    fn repeat(body: Self) -> C7Result<Self> {
        Self {
            blocks: add(body.blocks, 2)?,
            edges: add(body.edges, 3)?,
            depth: add(body.depth, 1)?,
            loops: add(body.loops, 1)?,
            ..body
        }
        .bounded()
    }
    fn call() -> Self {
        Self {
            blocks: 1,
            edges: 2,
            calls: 1,
            ..Self::default()
        }
    }
}
// A fragment token is not a public numeric ID. Its non-Clone ownership
// and a private tape brand prevent silently binding an equal foreign ordinal.
struct FragmentToken {
    ordinal: usize,
    brand: Arc<()>,
}
enum DraftPiece {
    Numeric(FragmentToken),
    Identity,
    If {
        left: String,
        right: String,
        yes: DraftSeqV1,
        no: DraftSeqV1,
    },
    Repeat {
        count: String,
        max: u64,
        body: DraftSeqV1,
    },
    Call {
        callee: String,
        args: Vec<String>,
        target: String,
    },
}
pub(super) struct DraftPieceV1 {
    piece: DraftPiece,
    stats: DraftStats,
}
pub(super) struct DraftSeqV1 {
    pieces: Vec<DraftPieceV1>,
    stats: DraftStats,
}
impl DraftSeqV1 {
    pub(super) fn new() -> Self {
        Self {
            pieces: Vec::new(),
            stats: DraftStats::default(),
        }
    }
    pub(super) fn push(&mut self, piece: DraftPieceV1) -> C7Result<()> {
        // Check before growth; a failed push leaves the existing sequence intact.
        require(self.pieces.len() < MAX_BLOCKS, "C7_LIMIT")?;
        let stats = self.stats.combine(piece.stats)?.partial_profile()?;
        self.pieces.push(piece);
        self.stats = stats;
        Ok(())
    }
}
impl DraftPieceV1 {
    pub(super) fn identity() -> Self {
        Self {
            piece: DraftPiece::Identity,
            stats: DraftStats::simple(),
        }
    }
    pub(super) fn if_else(
        left: &str,
        right: &str,
        yes: DraftSeqV1,
        no: DraftSeqV1,
    ) -> C7Result<Self> {
        let stats = DraftStats::branch(yes.stats, no.stats)?.partial_profile()?;
        require(
            !yes.pieces.is_empty() && !no.pieces.is_empty(),
            "C7_PROFILE",
        )?;
        name(left)?;
        name(right)?;
        Ok(Self {
            piece: DraftPiece::If {
                left: left.to_owned(),
                right: right.to_owned(),
                yes,
                no,
            },
            stats,
        })
    }
    pub(super) fn repeat(count: &str, max: u64, body: DraftSeqV1) -> C7Result<Self> {
        require(max <= 64, "C7_LIMIT")?;
        let stats = DraftStats::repeat(body.stats)?.partial_profile()?;
        require(!body.pieces.is_empty(), "C7_PROFILE")?;
        name(count)?;
        Ok(Self {
            piece: DraftPiece::Repeat {
                count: count.to_owned(),
                max,
                body,
            },
            stats,
        })
    }
    pub(super) fn call(callee: &str, args: &[&str], target: &str) -> C7Result<Self> {
        require(args.len() <= MAX_SLOTS, "C7_LIMIT")?;
        require(!args.is_empty(), "C7_PROFILE")?;
        name(callee)?;
        name(target)?;
        for a in args {
            name(a)?;
        }
        Ok(Self {
            piece: DraftPiece::Call {
                callee: callee.to_owned(),
                args: args.iter().map(|a| (*a).to_owned()).collect(),
                target: target.to_owned(),
            },
            stats: DraftStats::call(),
        })
    }
}
pub(super) struct DraftDefinitionV1 {
    name: String,
    formals: Vec<String>,
    ret: String,
    body: DraftSeqV1,
}
impl DraftDefinitionV1 {
    pub(super) fn new(
        name_: &str,
        formals: &[&str],
        ret: &str,
        body: DraftSeqV1,
    ) -> C7Result<Self> {
        require(formals.len() <= MAX_SLOTS, "C7_LIMIT")?;
        require(
            !formals.is_empty()
                && !body.pieces.is_empty()
                && body
                    .pieces
                    .iter()
                    .all(|p| matches!(&p.piece, DraftPiece::Numeric(_))),
            "C7_PROFILE",
        )?;
        name(name_)?;
        name(ret)?;
        for f in formals {
            name(f)?;
        }
        require(
            formals.iter().collect::<BTreeSet<_>>().len() == formals.len(),
            "C7_PROFILE",
        )?;
        Ok(Self {
            name: name_.to_owned(),
            formals: formals.iter().map(|f| (*f).to_owned()).collect(),
            ret: ret.to_owned(),
            body,
        })
    }
}
pub(super) struct DraftTapeV1<'a> {
    brand: Arc<()>,
    raw: Vec<&'a str>,
    bytes: usize,
}
impl<'a> DraftTapeV1<'a> {
    pub(super) fn new() -> Self {
        Self {
            brand: Arc::new(()),
            raw: Vec::new(),
            bytes: 0,
        }
    }
    #[cfg(feature = "runtime-mixed-host-experimental")]
    pub(super) fn tape_bytes(&self) -> usize {
        self.bytes
    }
    pub(super) fn numeric(&mut self, raw: &'a str) -> C7Result<DraftPieceV1> {
        let ordinal = self.raw.len();
        let bytes = add(self.bytes, add(raw.len(), 1)?)?;
        require(ordinal < MAX_BLOCKS && bytes <= MAX_TAPE, "C7_LIMIT")?;
        // Only a bounded candidate is scanned, and none of the text is copied here.
        require(!raw.is_empty() && raw.is_ascii(), "C7_FRAGMENT")?;
        self.raw.push(raw);
        self.bytes = bytes;
        Ok(DraftPieceV1 {
            piece: DraftPiece::Numeric(FragmentToken {
                ordinal,
                brand: Arc::clone(&self.brand),
            }),
            stats: DraftStats::simple(),
        })
    }
    fn check_lengths(&self) -> C7Result<()> {
        require(self.raw.len() <= MAX_BLOCKS, "C7_LIMIT")?;
        let mut bytes = 0;
        for raw in &self.raw {
            bytes = add(bytes, add(raw.len(), 1)?)?;
            require(bytes <= MAX_TAPE, "C7_LIMIT")?;
        }
        require(bytes == self.bytes, "C7_LIMIT")
    }
    fn assemble(&self) -> (String, Vec<Fragment>) {
        let mut source = String::with_capacity(self.bytes);
        let mut fragments = Vec::with_capacity(self.raw.len());
        for (ordinal, raw) in self.raw.iter().enumerate() {
            let start = source.len();
            source.push_str(raw);
            let end = source.len();
            fragments.push(Fragment {
                ordinal,
                extent: Span { start, end },
            });
            source.push('\n');
        }
        (source, fragments)
    }
}
// Recount actual structure independently of the incremental draft cache before
// source allocation. Even a privately malformed tree has bounded traversal.
fn actual_stats(seq: &DraftSeqV1, depth: usize) -> C7Result<DraftStats> {
    require(depth <= 4 && seq.pieces.len() <= MAX_BLOCKS, "C7_LIMIT")?;
    let mut stats = DraftStats::default();
    for p in &seq.pieces {
        let item = match &p.piece {
            DraftPiece::Numeric(_) | DraftPiece::Identity => DraftStats::simple(),
            DraftPiece::If { yes, no, .. } => {
                DraftStats::branch(actual_stats(yes, depth + 1)?, actual_stats(no, depth + 1)?)?
            }
            DraftPiece::Repeat { max, body, .. } => {
                require(*max <= 64, "C7_LIMIT")?;
                DraftStats::repeat(actual_stats(body, depth + 1)?)?
            }
            DraftPiece::Call { args, .. } => {
                require(args.len() <= MAX_SLOTS, "C7_LIMIT")?;
                DraftStats::call()
            }
        };
        stats = stats.combine(item)?;
    }
    Ok(stats)
}
fn uses(seq: &DraftSeqV1, tape: &DraftTapeV1<'_>, seen: &mut [bool]) -> C7Result<()> {
    for p in &seq.pieces {
        match &p.piece {
            DraftPiece::Numeric(t) => {
                require(Arc::ptr_eq(&t.brand, &tape.brand), "C7_BRAND")?;
                let used = seen
                    .get_mut(t.ordinal)
                    .ok_or_else(|| refusal("C7_FRAGMENT_USE"))?;
                require(!*used, "C7_FRAGMENT_USE")?;
                *used = true;
            }
            DraftPiece::If { yes, no, .. } => {
                uses(yes, tape, seen)?;
                uses(no, tape, seen)?;
            }
            DraftPiece::Repeat { body, .. } => uses(body, tape, seen)?,
            DraftPiece::Identity | DraftPiece::Call { .. } => {}
        }
    }
    Ok(())
}
fn profile_seq(seq: &DraftSeqV1, in_loop: bool) -> C7Result<()> {
    require(!seq.pieces.is_empty(), "C7_PROFILE")?;
    for p in &seq.pieces {
        match &p.piece {
            DraftPiece::Numeric(_) | DraftPiece::Identity => {}
            DraftPiece::If {
                left,
                right,
                yes,
                no,
            } => {
                require(in_loop, "C7_PROFILE")?;
                name(left)?;
                name(right)?;
                profile_seq(yes, true)?;
                profile_seq(no, true)?;
            }
            DraftPiece::Repeat { count, body, .. } => {
                require(!in_loop, "C7_PROFILE")?;
                name(count)?;
                profile_seq(body, true)?;
            }
            DraftPiece::Call {
                callee,
                args,
                target,
            } => {
                require(in_loop && !args.is_empty(), "C7_PROFILE")?;
                name(callee)?;
                name(target)?;
                for a in args {
                    name(a)?;
                }
            }
        }
    }
    Ok(())
}
#[rustfmt::skip] fn preflight(
    tape: &DraftTapeV1<'_>,
    root: &DraftSeqV1,
    child: &DraftDefinitionV1,
    specs: CatalogRef<'_>,
) -> C7Result<()> {
    tape.check_lengths()?;
    require(
        specs.len() <= MAX_SLOTS && child.formals.len() <= MAX_SLOTS,
        "C7_LIMIT",
    )?;
    let stats = actual_stats(root, 0)?.combine(actual_stats(&child.body, 0)?)?;
    // Reserve the two existing terminal blocks (root Finish and child Return).
    require(add(stats.blocks, 2)? <= MAX_BLOCKS, "C7_LIMIT")?;
    let mut seen = [false; MAX_BLOCKS];
    let seen = &mut seen[..tape.raw.len()];
    uses(root, tape, seen)?;
    uses(&child.body, tape, seen)?;
    require(seen.iter().all(|used| *used), "C7_FRAGMENT_USE")?;
    // Registration already validates the borrowed bytes; recheck bounded private
    // metadata before any source copy. Empty/no-ordinary-statement checks differ.
    require(
        tape.raw.iter().all(|raw| !raw.is_empty() && raw.is_ascii()),
        "C7_FRAGMENT",
    )?;
    require(
        (stats.loops, stats.ifs, stats.calls) == (1, 1, 1),
        "C7_PROFILE",
    )?;
    require(
        !child.formals.is_empty()
            && !child.body.pieces.is_empty()
            && child
                .body
                .pieces
                .iter()
                .all(|p| matches!(&p.piece, DraftPiece::Numeric(_))),
        "C7_PROFILE",
    )?;
    name(&child.name)?;
    name(&child.ret)?;
    for f in &child.formals {
        name(f)?;
    }
    require(
        child.formals.iter().collect::<BTreeSet<_>>().len() == child.formals.len(),
        "C7_PROFILE",
    )?;
    profile_seq(root, false)?;
    require(specs.len() != 0, "C7_PROFILE")?;
    match specs {
        CatalogRef::Legacy(v) => {
            for s in v {
                name(&s.name)?;
                require(matches!(&s.kind, InputKind::Dense { .. }), "C7_PROFILE")?;
            }
        }
        #[cfg(feature = "runtime-mixed-csc-experimental")]
        CatalogRef::Csc(v) => {
            for s in v {
                name(&s.name)?;
            }
        } #[cfg(feature = "runtime-mixed-array-experimental")] CatalogRef::Array(v) => { for s in v { name(&s.name)?; s.checked().map_err(|e| refusal(e.code))?; } }
    }
    Ok(())
}

// Byte extents include only the caller's raw fragment, never the synthetic LF.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Fragment {
    pub(super) ordinal: usize,
    pub(super) extent: Span,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MappedSpan {
    Raw {
        fragment: usize,
        local: Span,
        combined: Span,
    },
    Synthetic {
        fragment: usize,
        combined: Span,
    },
}
pub(super) fn map_span(fragments: &[Fragment], span: Span) -> Option<MappedSpan> {
    if span.start >= span.end {
        return None;
    }
    let mut found = None;
    for f in fragments {
        let mapped = if f.extent.start <= span.start && span.end <= f.extent.end {
            Some(MappedSpan::Raw {
                fragment: f.ordinal,
                local: Span {
                    start: span.start - f.extent.start,
                    end: span.end - f.extent.start,
                },
                combined: span,
            })
        } else if f.extent.end == span.start && span.start.checked_add(1) == Some(span.end) {
            Some(MappedSpan::Synthetic {
                fragment: f.ordinal,
                combined: span,
            })
        } else {
            None
        };
        if let Some(mapped) = mapped {
            if found.is_some() {
                return None;
            }
            found = Some(mapped);
        }
    }
    found
}
fn mapped_failure(failure: Failure, fragments: &[Fragment]) -> C7Failure {
    let origin = map_span(fragments, failure.span);
    C7Failure { failure, origin }
}
fn source_map_error(span: Span) -> C7Failure {
    // An inconsistent actual statement partition is not a valid local statement.
    C7Failure {
        failure: err("C7_SOURCE_MAP", span),
        origin: None,
    }
}
// The ordinary parser has already recovered exact absolute assignment extents.
// Partition them without lexing, reparsing, guessing offsets or assigning
// synthetic separators to adjacent source. Each fragment is a contiguous group.
pub(super) fn partition(spans: &[Span], fragments: &[Fragment]) -> C7Result<Vec<Range>> {
    require(
        fragments.len() <= MAX_BLOCKS && spans.len() <= MAX_BINDS,
        "C7_SOURCE_MAP",
    )?;
    let mut next = 0;
    for (ordinal, f) in fragments.iter().enumerate() {
        if f.ordinal != ordinal
            || f.extent.start != next
            || f.extent.start >= f.extent.end
            || f.extent.end >= MAX_TAPE
        {
            return Err(source_map_error(ROOT));
        }
        next = f.extent.end + 1;
    }
    let mut groups = [None::<Range>; MAX_BLOCKS];
    let mut end = 0;
    for (i, &span) in spans.iter().enumerate() {
        if span.start < end || span.start >= span.end {
            return Err(source_map_error(span));
        }
        let Some(MappedSpan::Raw { fragment, .. }) = map_span(fragments, span) else {
            return Err(source_map_error(span));
        };
        let group = &mut groups[fragment];
        if let Some(g) = group {
            if add(g.first, g.count)? != i {
                return Err(source_map_error(span));
            }
            g.count = add(g.count, 1)?;
            g.span.end = span.end;
        } else {
            *group = Some(Range {
                first: i,
                count: 1,
                span,
            });
        }
        end = span.end;
    }
    // Only after all actual extents have been assigned can a no-statement raw
    // (comment/whitespace/semicolon-only) be identified. Ascending ordinal.
    groups[..fragments.len()]
        .iter()
        .map(|group| group.ok_or_else(|| refusal("C7_FRAGMENT")))
        .collect()
}
pub(super) struct RequestHasher {
    hash: crate::content_digest::StreamSha,
    bytes: usize,
    #[cfg(feature = "runtime-mixed-csc-experimental")]
    profile: u8,
}
enum RangeEncoding<'a> {
    Fragments {
        map: &'a [Fragment],
        used: [bool; MAX_BLOCKS],
    },
    Exact,
}
impl RequestHasher {
    pub(super) fn new() -> Self {
        Self {
            hash: crate::content_digest::StreamSha::new(),
            bytes: 0,
            #[cfg(feature = "runtime-mixed-csc-experimental")]
            profile: 1,
        }
    }
    #[rustfmt::skip]    pub(super) fn select_profile(&mut self, profile: u8) -> C7Result<()> {
        #[cfg(feature = "runtime-mixed-csc-experimental")]
        {
            self.profile = profile;
        } #[cfg(feature="runtime-mixed-array-experimental")] if profile==3{return self.byte(profile);}
        require(
            profile == 1 || cfg!(feature = "runtime-mixed-csc-experimental") && profile == 2,
            "C7_PROFILE",
        )?;
        self.byte(profile)
    }
    #[cfg(feature = "runtime-mixed-csc-experimental")]
    pub(super) fn csc_profile(&self) -> bool {
        self.profile == 2
    }
    pub(super) fn bytes(&mut self, raw: &[u8]) -> C7Result<()> {
        self.bytes = add(self.bytes, raw.len())?;
        self.hash.update(raw).ok_or_else(|| refusal("C7_LIMIT"))
    }
    pub(super) fn byte(&mut self, b: u8) -> C7Result<()> {
        self.bytes(&[b])
    }
    pub(super) fn u32(&mut self, n: usize) -> C7Result<()> {
        self.bytes(
            &u32::try_from(n)
                .map_err(|_| refusal("C7_LIMIT"))?
                .to_le_bytes(),
        )
    }
    pub(super) fn u64(&mut self, n: u64) -> C7Result<()> {
        self.bytes(&n.to_le_bytes())
    }
    pub(super) fn index64(&mut self, n: usize) -> C7Result<()> {
        self.u64(u64::try_from(n).map_err(|_| refusal("C7_LIMIT"))?)
    }
    pub(super) fn string(&mut self, s: &str) -> C7Result<()> {
        name(s)?; // bounded ASCII identifier before any byte scan/hash
        self.u32(s.len())?;
        self.bytes(s.as_bytes())
    }
    pub(super) fn span(&mut self, s: Span) -> C7Result<()> {
        self.index64(s.start)?;
        self.index64(s.end)
    }
    pub(super) fn range(&mut self, r: Range) -> C7Result<()> {
        self.index64(r.first)?;
        self.index64(r.count)?;
        self.span(r.span)
    }
    #[rustfmt::skip]    pub(super) fn specs(&mut self, specs: CatalogRef<'_>) -> C7Result<()> {
        require(specs.len() <= MAX_SLOTS, "C7_LIMIT")?;
        self.u32(specs.len())?;
        match specs {
            CatalogRef::Legacy(v) => {
                for s in v {
                    let InputKind::Dense {
                        max_backing_bytes,
                        allow_column,
                    } = s.kind
                    else {
                        return Err(refusal("C7_PROFILE"));
                    };
                    self.byte(0x02)?;
                    self.string(&s.name)?;
                    self.byte(1)?;
                    self.byte(2)?;
                    self.u64(s.shape[0])?;
                    self.u64(s.shape[1])?;
                    self.u64(max_backing_bytes)?;
                    self.byte(u8::from(allow_column))?;
                }
            }
            #[cfg(feature = "runtime-mixed-csc-experimental")]
            CatalogRef::Csc(v) => {
                use super::super::canonical_csc::CscSpecKind;
                require(self.csc_profile(), "C7_PROFILE")?;
                for s in v {
                    self.byte(0x02)?;
                    self.string(&s.name)?;
                    let (kind, cap, view, max) = match s.kind {
                        CscSpecKind::Dense { cap, view } => (1, cap, view, None),
                        CscSpecKind::Csc { max_nnz, cap } => (2, cap, false, Some(max_nnz)),
                    };
                    self.byte(kind)?;
                    self.byte(2)?;
                    self.u64(s.axes[0])?;
                    self.u64(s.axes[1])?;
                    if let Some(u) = max {
                        self.u64(u)?;
                    }
                    self.u64(cap)?;
                    self.byte(u8::from(view))?;
                }
            } #[cfg(feature = "runtime-mixed-array-experimental")] CatalogRef::Array(v) => { require(self.array_profile(), "C7_PROFILE")?; for s in v { s.checked().map_err(|e| refusal(e.code))?; self.byte(0x02)?; self.string(&s.name)?; self.byte(1)?; let axes = s.shape.axes(); self.byte(axes.len() as u8)?; for &d in axes { self.u64(d)?; } self.u64(s.cap)?; self.byte(u8::from(s.affine))?; } }
        }
        Ok(())
    }
    pub(super) fn names(&mut self, names: &[String]) -> C7Result<()> {
        require(names.len() <= MAX_SLOTS, "C7_LIMIT")?;
        self.u32(names.len())?;
        for n in names {
            self.string(n)?;
        }
        Ok(())
    }
    fn numeric(&mut self, r: Range, mode: &mut RangeEncoding<'_>) -> C7Result<()> {
        self.byte(0x11)?;
        match mode {
            RangeEncoding::Exact => self.range(r),
            RangeEncoding::Fragments { map, used } => {
                let Some(MappedSpan::Raw { fragment, .. }) = map_span(map, r.span) else {
                    return Err(source_map_error(r.span));
                };
                let seen = used
                    .get_mut(fragment)
                    .ok_or_else(|| refusal("C7_FRAGMENT_USE"))?;
                require(
                    !*seen && fragment < map.len() && r.count > 0,
                    "C7_FRAGMENT_USE",
                )?;
                *seen = true;
                self.u32(fragment)
            }
        }
    }
    fn sequence(
        &mut self,
        seq: &[Piece],
        mode: &mut RangeEncoding<'_>,
        depth: usize,
        nodes: &mut usize,
    ) -> C7Result<()> {
        require(depth <= 4 && seq.len() <= MAX_BLOCKS, "C7_LIMIT")?;
        *nodes = add(*nodes, seq.len())?;
        require(*nodes <= MAX_BLOCKS, "C7_LIMIT")?;
        self.byte(0x10)?;
        self.u32(seq.len())?;
        for p in seq {
            match p {
                Piece::Numeric(r) => self.numeric(*r, mode)?,
                Piece::Identity => self.byte(0x12)?,
                Piece::If {
                    left,
                    right,
                    yes,
                    no,
                } => {
                    self.byte(0x13)?;
                    self.string(left)?;
                    self.string(right)?;
                    self.sequence(yes, mode, depth + 1, nodes)?;
                    self.sequence(no, mode, depth + 1, nodes)?;
                }
                Piece::Loop { count, max, body } => {
                    self.byte(0x14)?;
                    self.string(count)?;
                    self.u64(*max)?;
                    self.sequence(body, mode, depth + 1, nodes)?;
                }
                Piece::Call {
                    callee,
                    args,
                    target,
                } => {
                    self.byte(0x15)?;
                    self.string(callee)?;
                    self.names(args)?;
                    self.string(target)?;
                }
            }
        }
        Ok(())
    }
    fn request(&mut self, req: &Request, mode: &mut RangeEncoding<'_>) -> C7Result<()> {
        let mut nodes = 0;
        self.sequence(&req.root, mode, 0, &mut nodes)?;
        let child = &req.child;
        require(add(nodes, child.body.len())? <= MAX_BLOCKS, "C7_LIMIT")?;
        self.byte(0x20)?;
        self.u32(1)?;
        self.byte(0x21)?;
        self.string(&child.name)?;
        self.names(&child.formals)?;
        self.string(&child.ret)?;
        self.byte(0x10)?;
        self.u32(child.body.len())?;
        for &r in &child.body {
            self.numeric(r, mode)?;
        }
        Ok(())
    }
    pub(super) fn exact_request(&mut self, req: &Request) -> C7Result<()> {
        self.request(req, &mut RangeEncoding::Exact)
    }
    pub(super) fn finish(self) -> ([u8; 32], usize) {
        (self.hash.finish(), self.bytes)
    }
}
fn validate_source_map(source: &str, map: &[Fragment]) -> C7Result<()> {
    require(
        source.len() <= MAX_TAPE && map.len() <= MAX_BLOCKS,
        "C7_LIMIT",
    )?;
    require(source.is_ascii(), "C7_SOURCE_MAP")?;
    let mut next = 0;
    for (ordinal, f) in map.iter().enumerate() {
        let s = f.extent;
        if f.ordinal != ordinal
            || s.start != next
            || s.start >= s.end
            || source.as_bytes().get(s.end) != Some(&b'\n')
        {
            return Err(source_map_error(s));
        }
        next = add(s.end, 1)?;
    }
    require(next == source.len(), "C7_SOURCE_MAP")
}
// The only RequestID encoder, for both C7a1 issuance and C7a2 seal reencoding.
pub(super) fn canonical_id(
    source: &str,
    fragments: &[Fragment],
    request: &Request,
    specs: CatalogRef<'_>,
) -> C7Result<([u8; 32], usize)> {
    validate_source_map(source, fragments)?;
    let mut h = RequestHasher::new();
    h.bytes(b"NUMVERIS-MIXED-REQUEST\0")?;
    h.u32(1)?;
    h.byte(1)?;
    h.byte(1)?;
    h.select_profile(specs.profile())?;
    h.specs(specs)?;
    let mut mode = RangeEncoding::Fragments {
        map: fragments,
        used: [false; MAX_BLOCKS],
    };
    h.request(request, &mut mode)?;
    let RangeEncoding::Fragments { used, .. } = mode else {
        return Err(refusal("C7_FRAGMENT_USE"));
    };
    require(
        used[..fragments.len()].iter().all(|v| *v),
        "C7_FRAGMENT_USE",
    )?;
    h.byte(0x30)?;
    h.u32(fragments.len())?;
    for f in fragments {
        let raw = &source.as_bytes()[f.extent.start..f.extent.end];
        h.byte(0x31)?;
        h.u32(f.ordinal)?;
        h.u32(raw.len())?;
        h.bytes(raw)?;
    }
    Ok(h.finish())
}
fn numeric_range(t: FragmentToken, ranges: &[Range]) -> C7Result<Range> {
    ranges
        .get(t.ordinal)
        .copied()
        .ok_or_else(|| refusal("C7_FRAGMENT_USE"))
}
fn resolve_draft(seq: DraftSeqV1, ranges: &[Range]) -> C7Result<Vec<Piece>> {
    seq.pieces
        .into_iter()
        .map(|p| {
            Ok(match p.piece {
                DraftPiece::Numeric(t) => Piece::Numeric(numeric_range(t, ranges)?),
                DraftPiece::Identity => Piece::Identity,
                DraftPiece::If {
                    left,
                    right,
                    yes,
                    no,
                } => Piece::If {
                    left,
                    right,
                    yes: resolve_draft(yes, ranges)?,
                    no: resolve_draft(no, ranges)?,
                },
                DraftPiece::Repeat { count, max, body } => Piece::Loop {
                    count,
                    max,
                    body: resolve_draft(body, ranges)?,
                },
                DraftPiece::Call {
                    callee,
                    args,
                    target,
                } => Piece::Call {
                    callee,
                    args,
                    target,
                },
            })
        })
        .collect()
}
fn resolve_child(child: DraftDefinitionV1, ranges: &[Range]) -> C7Result<Definition> {
    let body = child
        .body
        .pieces
        .into_iter()
        .map(|p| match p.piece {
            DraftPiece::Numeric(t) => numeric_range(t, ranges),
            _ => Err(refusal("C7_PROFILE")),
        })
        .collect::<C7Result<_>>()?;
    Ok(Definition {
        name: child.name,
        formals: child.formals,
        ret: child.ret,
        body,
    })
}
// Do not retain the raw fragment registry, brand, draft tree or any additional
// copy of source text. The shared old issuer owns exactly one immutable source
// Arc; each numeric Plan retains that same owner. This core has no outer seal.
#[derive(Debug)]
pub(super) struct IssuedRequestV1 {
    pub(super) core: MixedPlan,
    pub(super) fragments: Vec<Fragment>,
    pub(super) request_id: [u8; 32],
    pub(super) preimage_bytes: usize,
}
impl IssuedRequestV1 {
    #[cfg(test)]
    pub(super) fn core(&self) -> &MixedPlan {
        &self.core
    }
    #[cfg(test)]
    pub(super) fn request_id(&self) -> [u8; 32] {
        self.request_id
    }
    #[cfg(test)]
    pub(super) fn preimage_bytes(&self) -> usize {
        self.preimage_bytes
    }
    pub(super) fn fragments(&self) -> &[Fragment] {
        &self.fragments
    }
    #[cfg(test)]
    pub(super) fn map_span(&self, span: Span) -> Option<MappedSpan> {
        map_span(&self.fragments, span)
    }
}
pub(super) fn finish(
    tape: DraftTapeV1<'_>,
    root: DraftSeqV1,
    child: DraftDefinitionV1,
    specs: &[InputSpec],
) -> C7Result<IssuedRequestV1> {
    finish_catalog(tape, root, child, CatalogRef::Legacy(specs))
}
#[rustfmt::skip] pub(super) fn finish_catalog(
    tape: DraftTapeV1<'_>,
    root: DraftSeqV1,
    child: DraftDefinitionV1,
    specs: CatalogRef<'_>,
) -> C7Result<IssuedRequestV1> {
    preflight(&tape, &root, &child, specs)?;
    let (source, fragments) = tape.assemble(); #[cfg(feature="runtime-mixed-array-experimental")] let (ast, spans) = parse_catalog(&source, specs.profile()==3).map_err(|e| mapped_failure(e, &fragments))?; #[cfg(not(feature="runtime-mixed-array-experimental"))]
    let (ast, spans) = parse_catalog(&source).map_err(|e| mapped_failure(e, &fragments))?;
    let ranges = partition(&spans, &fragments)?;
    let request = Request {
        root: resolve_draft(root, &ranges)?,
        child: resolve_child(child, &ranges)?,
    };
    let (request_id, preimage_bytes) = canonical_id(&source, &fragments, &request, specs)?;
    let g = specs.guards().map_err(|e| mapped_failure(e, &fragments))?;
    let info = request_info(&request, &source).map_err(|e| mapped_failure(e, &fragments))?;
    let core = issue_mixed_catalog(
        &source,
        &request,
        specs,
        &g,
        &info,
        ast.into_iter().map(Some).collect(),
    )
    .map_err(|e| mapped_failure(e, &fragments))?;
    Ok(IssuedRequestV1 {
        core,
        fragments,
        request_id,
        preimage_bytes,
    })
}

impl fmt::Debug for DraftPieceV1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DraftPieceV1")
            .field("stats", &self.stats)
            .finish_non_exhaustive()
    }
}
impl fmt::Debug for DraftDefinitionV1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DraftDefinitionV1")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests;

#[cfg(feature = "runtime-mixed-array-experimental")]
impl RequestHasher {
    pub(super) fn array_profile(&self) -> bool {
        self.profile == 3
    }
}
