//! Strict visible full-root Linux cgroup v2 domain probe.
//! Finite bounds are snapshots, not reservations or adversarial attestations.
use super::*;
use std::os::unix::{ffi::OsStrExt, fs::MetadataExt};
use std::path::Path;

const MOUNT_CAP: usize = 393_216;
const CONTROL_CAP: usize = 4096;
const PATH_CAP: usize = 4095;
const ROWS: usize = 4096;
const LEVELS: usize = 257;
const SLOT: usize = 256;
const AFFINITY_CAP: usize = 8192;
const ROOT_DEV: u8 = 0;
const TYPE_ID: u8 = 1;
const LIST_ID: u8 = 2;
const SUBTREE_ID: u8 = 3;
const PROCS_ID: u8 = 4;
const MAX_ID: u8 = 5;
const CURRENT_ID: u8 = 6;
const CPU_ID: u8 = 7;
const MEM: u8 = 1;
const CPU: u8 = 2;
type H<T> = Result<T, ReadFailure>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProcFile {
    SelfMembership,
    ThreadMembership,
    MountInfo,
    ThreadStatus,
}
impl ProcFile {
    fn path(self) -> &'static str {
        match self {
            Self::SelfMembership => "/proc/self/cgroup",
            Self::ThreadMembership => "/proc/thread-self/cgroup",
            Self::MountInfo => "/proc/self/mountinfo",
            Self::ThreadStatus => "/proc/thread-self/status",
        }
    }
    fn cap(self) -> usize {
        if self == Self::MountInfo {
            MOUNT_CAP
        } else {
            FILE_CAP
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PathKind {
    Directory,
    File,
    Symlink,
    Other,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PathMeta {
    dev: u64,
    ino: u64,
    kind: PathKind,
}
impl PathMeta {
    fn from_metadata(m: &std::fs::Metadata) -> Self {
        let t = m.file_type();
        let kind = if t.is_symlink() {
            PathKind::Symlink
        } else if t.is_dir() {
            PathKind::Directory
        } else if t.is_file() {
            PathKind::File
        } else {
            PathKind::Other
        };
        Self {
            dev: m.dev(),
            ino: m.ino(),
            kind,
        }
    }
}
trait Source {
    fn read_proc<'a>(
        &mut self,
        file: ProcFile,
        buf: &'a mut [u8],
        cancel: &AtomicBool,
    ) -> H<&'a [u8]>;
    fn metadata(&mut self, path: &[u8], cancel: &AtomicBool) -> H<Option<PathMeta>>;
    fn read_control<'a>(
        &mut self,
        path: &[u8],
        expected: PathMeta,
        buf: &'a mut [u8],
        cancel: &AtomicBool,
    ) -> H<&'a [u8]>;
    fn worker_hint(&mut self) -> Fact<u32>;
}
struct Actual;
fn native_path(bytes: &[u8]) -> &Path {
    Path::new(std::ffi::OsStr::from_bytes(bytes))
}
fn unavailable(reason: Reason) -> ReadFailure {
    ReadFailure::Unavailable(reason)
}
fn changed() -> ReadFailure {
    unavailable(Reason::Changed)
}
fn incomplete() -> ReadFailure {
    unavailable(Reason::IncompleteHierarchy)
}
fn known<T>(result: Parsed<T>) -> H<T> {
    result.map_err(unavailable)
}
impl Source for Actual {
    fn read_proc<'a>(
        &mut self,
        file: ProcFile,
        buf: &'a mut [u8],
        cancel: &AtomicBool,
    ) -> H<&'a [u8]> {
        read_cancel(cancel)?;
        let r = File::open(file.path());
        read_cancel(cancel)?;
        read_bounded(&mut r?, buf, file.cap(), cancel)
    }
    fn metadata(&mut self, path: &[u8], cancel: &AtomicBool) -> H<Option<PathMeta>> {
        read_cancel(cancel)?;
        let r = std::fs::symlink_metadata(native_path(path));
        read_cancel(cancel)?;
        match r {
            Ok(m) => Ok(Some(PathMeta::from_metadata(&m))),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }
    fn read_control<'a>(
        &mut self,
        path: &[u8],
        expected: PathMeta,
        buf: &'a mut [u8],
        cancel: &AtomicBool,
    ) -> H<&'a [u8]> {
        read_cancel(cancel)?;
        let r = File::open(native_path(path));
        read_cancel(cancel)?;
        let mut f = r?;
        let opened = file_identity(&f, cancel)?;
        if opened != expected {
            return Err(changed());
        }
        let result = read_bounded(&mut f, buf, CONTROL_CAP, cancel);
        if matches!(result, Err(ReadFailure::Cancelled | ReadFailure::Invariant)) {
            return result;
        }
        // Even on an ordinary read failure, check actual opened file identity.
        if file_identity(&f, cancel)? != expected {
            return Err(changed());
        }
        result
    }
    fn worker_hint(&mut self) -> Fact<u32> {
        super::Source::worker_hint(&mut ProcSource)
    }
}
fn file_identity(f: &File, cancel: &AtomicBool) -> H<PathMeta> {
    read_cancel(cancel)?;
    let r = f.metadata();
    read_cancel(cancel)?;
    Ok(PathMeta::from_metadata(&r?))
}
fn proc_read<'a>(
    src: &mut impl Source,
    file: ProcFile,
    buf: &'a mut [u8],
    cancel: &AtomicBool,
) -> H<&'a [u8]> {
    read_cancel(cancel)?;
    let r = src.read_proc(file, buf, cancel);
    read_cancel(cancel)?;
    let b = r?;
    if b.len() > file.cap() {
        return Err(ReadFailure::Invariant);
    }
    Ok(b)
}
fn meta(src: &mut impl Source, path: &[u8], cancel: &AtomicBool) -> H<Option<PathMeta>> {
    read_cancel(cancel)?;
    let r = src.metadata(path, cancel);
    read_cancel(cancel)?;
    r
}
fn hint(src: &mut impl Source, cancel: &AtomicBool) -> H<Fact<u32>> {
    read_cancel(cancel)?;
    let value = src.worker_hint();
    read_cancel(cancel)?;
    Ok(value)
}
fn checked_control<'a>(
    src: &mut impl Source,
    path: &[u8],
    expected: PathMeta,
    buf: &'a mut [u8],
    cancel: &AtomicBool,
) -> H<&'a [u8]> {
    read_cancel(cancel)?;
    let r = src.read_control(path, expected, buf, cancel);
    read_cancel(cancel)?;
    if matches!(r, Err(ReadFailure::Cancelled | ReadFailure::Invariant)) {
        return r;
    }
    if meta(src, path, cancel)? != Some(expected) {
        return Err(changed());
    }
    let b = r?;
    if b.len() > CONTROL_CAP {
        return Err(ReadFailure::Invariant);
    }
    Ok(b)
}
fn bad<T>() -> H<T> {
    Err(unavailable(Reason::Malformed))
}
fn large<T>() -> H<T> {
    Err(unavailable(Reason::TooLarge))
}
fn ctrl(b: u8) -> bool {
    b < 32 || b == 127
}

struct Scratch<'a> {
    mount_a: &'a mut [u8],
    mount_b: &'a mut [u8],
    file: &'a mut [u8],
    records: &'a mut [u8],
    mountpoint: &'a mut [u8],
    membership: &'a mut [u8],
    path: &'a mut [u8],
    decode: &'a mut [u8],
    prefix: &'a mut [u8],
    affinity: &'a mut [u8],
    ids: &'a mut [u8],
}
impl<'a> Scratch<'a> {
    fn new(w: &'a mut [u8], cancel: &AtomicBool) -> H<Self> {
        if w.len() != LINUX_PROBE_WORKSPACE_BYTES_V1 {
            return Err(ReadFailure::Invariant);
        }
        let (mount_a, w) = w.split_at_mut(MOUNT_CAP + 1);
        let (mount_b, w) = w.split_at_mut(MOUNT_CAP + 1);
        let (file, w) = w.split_at_mut(FILE_CAP + 1);
        let (records, w) = w.split_at_mut(LEVELS * SLOT);
        let (mountpoint, w) = w.split_at_mut(4096);
        let (membership, w) = w.split_at_mut(4096);
        let (path, w) = w.split_at_mut(4096);
        let (decode, w) = w.split_at_mut(4096);
        let (prefix, w) = w.split_at_mut(LEVELS * 16);
        let (affinity, w) = w.split_at_mut(AFFINITY_CAP);
        let (ids, tail) = w.split_at_mut(ROWS * 8);
        if tail.len() != 69_357 {
            return Err(ReadFailure::Invariant);
        }
        for chunk in records.chunks_mut(READ_CHUNK) {
            read_cancel(cancel)?;
            chunk.fill(0);
            read_cancel(cancel)?;
        }
        Ok(Self {
            mount_a,
            mount_b,
            file,
            records,
            mountpoint,
            membership,
            path,
            decode,
            prefix,
            affinity,
            ids,
        })
    }
}
const _: () = assert!(
    2 * (MOUNT_CAP + 1)
        + (FILE_CAP + 1)
        + LEVELS * SLOT
        + 4 * 4096
        + LEVELS * 16
        + AFFINITY_CAP
        + ROWS * 8
        == 979_219
);
fn put64(bytes: &mut [u8], at: usize, value: u64) {
    bytes[at..at + 8].copy_from_slice(&value.to_le_bytes());
}
fn get64(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(bytes[at..at + 8].try_into().expect("fixed field"))
}
fn put16(bytes: &mut [u8], at: usize, value: u16) {
    bytes[at..at + 2].copy_from_slice(&value.to_le_bytes());
}
fn get16(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes(bytes[at..at + 2].try_into().expect("fixed field"))
}

fn canonical(path: &[u8], membership: bool) -> H<usize> {
    if path.len() > PATH_CAP {
        return large();
    }
    if path.first() != Some(&b'/')
        || path.contains(&0)
        || (membership && path.iter().any(|b| ctrl(*b)))
    {
        return bad();
    }
    if path == b"/" {
        return Ok(0);
    }
    let mut count = 0usize;
    for c in path[1..].split(|b| *b == b'/') {
        if c == b".." {
            return Err(incomplete());
        }
        if c.is_empty() || c == b"." {
            return bad();
        }
        if c.len() > 255 {
            return large();
        }
        count += 1;
        if count >= LEVELS {
            return large();
        }
    }
    Ok(count)
}
fn membership(bytes: &[u8]) -> H<&[u8]> {
    let bytes = bytes.strip_suffix(b"\n").unwrap_or(bytes);
    let mut pure = None;
    let mut legacy = false;
    let mut malformed = false;
    for line in bytes.split(|b| *b == b'\n') {
        if let Some(path) = line.strip_prefix(b"0::") {
            if pure.replace(path).is_some() {
                return Err(unavailable(Reason::Ambiguous));
            }
        } else {
            let mut p = line.splitn(3, |b| *b == b':');
            let h = p.next().unwrap_or_default();
            let c = p.next();
            let path = p.next();
            if !is_decimal(h) || c.is_none() || path.is_none() || h == b"0" {
                malformed = true;
            } else {
                let id = known(decimal(h))?;
                if id == 0
                    || c.is_some_and(|w| w.is_empty())
                    || path.is_none_or(|x| x.first() != Some(&b'/'))
                {
                    malformed = true;
                } else {
                    legacy = true;
                }
            }
        }
    }
    if malformed {
        return bad();
    }
    if legacy {
        return Err(unavailable(Reason::UnsupportedHierarchy));
    }
    let path = pure.ok_or(unavailable(Reason::Malformed))?;
    canonical(path, true)?;
    Ok(path)
}
fn decode_path<'a>(raw: &[u8], out: &'a mut [u8], cg: bool) -> H<&'a [u8]> {
    let mut i = 0usize;
    let mut n = 0;
    while i < raw.len() {
        let b = raw[i];
        i += 1;
        let decoded = if b == b'\\' {
            let escape = raw.get(i..i + 3).ok_or(unavailable(Reason::Malformed))?;
            i += 3;
            match escape {
                b"040" => b' ',
                b"011" => b'\t',
                b"012" => b'\n',
                b"134" => b'\\',
                _ => return bad(),
            }
        } else {
            if ctrl(b) {
                return bad();
            }
            b
        };
        if n >= PATH_CAP {
            return large();
        }
        out[n] = decoded;
        n += 1;
    }
    let b = &out[..n];
    match canonical(b, false) {
        Err(ReadFailure::Unavailable(Reason::IncompleteHierarchy)) if !cg => return bad(),
        other => {
            other?;
        }
    }
    Ok(b)
}
fn path_prefix(prefix: &[u8], path: &[u8]) -> bool {
    prefix == b"/"
        || path == prefix
        || path
            .strip_prefix(prefix)
            .is_some_and(|x| x.first() == Some(&b'/'))
}
#[derive(Clone, Copy)]
struct MountRow<'a> {
    id: u64,
    major: u32,
    minor: u32,
    root: &'a [u8],
    point: &'a [u8],
    kind: &'a [u8],
}
fn mount_row(line: &[u8]) -> H<MountRow<'_>> {
    if line.is_empty() || line.iter().any(|b| ctrl(*b)) {
        return bad();
    }
    let mut parts = line.split(|b| *b == b' ');
    let mut next = || {
        parts
            .next()
            .filter(|x| !x.is_empty())
            .ok_or(unavailable(Reason::Malformed))
    };
    let id = known(decimal(next()?))?;
    let parent = known(decimal(next()?))?;
    if id == 0 || parent == 0 {
        return bad();
    }
    let dev = next()?;
    let mut pair = dev.split(|b| *b == b':');
    let major = known(decimal(pair.next().ok_or(unavailable(Reason::Malformed))?))?;
    let minor = known(decimal(pair.next().ok_or(unavailable(Reason::Malformed))?))?;
    if pair.next().is_some() {
        return bad();
    }
    let major = u32::try_from(major).map_err(|_| unavailable(Reason::Overflow))?;
    let minor = u32::try_from(minor).map_err(|_| unavailable(Reason::Overflow))?;
    let root = next()?;
    let point = next()?;
    let _options = next()?;
    loop {
        let t = next()?;
        if t == b"-" {
            break;
        }
        if t.first() == Some(&b':') {
            return bad();
        }
    }
    let kind = next()?;
    let source = next()?;
    let superoptions = next()?;
    if kind == b"-" || source == b"-" || superoptions == b"-" || parts.next().is_some() {
        return bad();
    }
    Ok(MountRow {
        id,
        major,
        minor,
        root,
        point,
        kind,
    })
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Mount {
    id: u64,
    major: u32,
    minor: u32,
    len: usize,
}
fn mount_lines(bytes: &[u8]) -> impl Iterator<Item = &[u8]> {
    bytes
        .strip_suffix(b"\n")
        .unwrap_or(bytes)
        .split(|b| *b == b'\n')
}
fn mountinfo(
    bytes: &[u8],
    out: &mut [u8],
    decode: &mut [u8],
    ids: &mut [u8],
    cancel: &AtomicBool,
) -> H<Mount> {
    let mut selected = None;
    for (count, line) in mount_lines(bytes).enumerate() {
        read_cancel(cancel)?;
        if count >= ROWS {
            return large();
        }
        let row = mount_row(line)?;
        for at in 0..count {
            if at % 4096 == 0 {
                read_cancel(cancel)?;
            }
            if get64(ids, at * 8) == row.id {
                return Err(unavailable(Reason::Ambiguous));
            }
        }
        put64(ids, count * 8, row.id);
        let cg = row.kind == b"cgroup2";
        let root = decode_path(row.root, decode, cg)? == b"/";
        let p = decode_path(row.point, decode, cg)?;
        if cg && root {
            if selected.is_some() {
                return Err(unavailable(Reason::Ambiguous));
            }
            out[..p.len()].copy_from_slice(p);
            selected = Some(Mount {
                id: row.id,
                major: row.major,
                minor: row.minor,
                len: p.len(),
            });
        }
    }
    let m = selected.ok_or(incomplete())?;
    let point = &out[..m.len];
    let mut seen = [false; LEVELS];
    for line in mount_lines(bytes) {
        read_cancel(cancel)?;
        let row = mount_row(line)?;
        if row.id == m.id {
            continue;
        }
        let p = decode_path(row.point, decode, row.kind == b"cgroup2")?;
        if path_prefix(point, p) {
            return Err(incomplete());
        }
        if path_prefix(p, point) {
            let depth = canonical(p, false)?;
            if seen[depth] {
                return Err(incomplete());
            }
            seen[depth] = true;
        }
    }
    Ok(m)
}
fn device_parts(dev: u64) -> (u32, u32) {
    (
        ((dev >> 8) & 0xfff | (dev >> 32) & 0xffff_f000) as u32,
        ((dev) & 0xff | (dev >> 12) & 0xffff_ff00) as u32,
    )
}
fn trust(meta: PathMeta, kind: PathKind, m: Option<Mount>) -> H<PathMeta> {
    if meta.kind != kind || m.is_some_and(|x| device_parts(meta.dev) != (x.major, x.minor)) {
        return Err(incomplete());
    }
    Ok(meta)
}
fn same_pair(bytes: &[u8], at: usize, m: PathMeta) -> bool {
    get64(bytes, at) == m.dev && get64(bytes, at + 8) == m.ino
}
fn put_pair(bytes: &mut [u8], at: usize, m: PathMeta) {
    put64(bytes, at, m.dev);
    put64(bytes, at + 8, m.ino);
}
fn prefix_end(path: &[u8], prior: usize) -> Option<usize> {
    if prior == 0 {
        return Some(1);
    }
    if prior == path.len() {
        return None;
    }
    Some(
        path[prior + usize::from(prior != 1)..]
            .iter()
            .position(|b| *b == b'/')
            .map_or(path.len(), |next| next + prior + usize::from(prior != 1)),
    )
}
fn prefixes(
    src: &mut impl Source,
    path: &[u8],
    table: &mut [u8],
    pass_b: bool,
    m: Mount,
    cancel: &AtomicBool,
) -> H<()> {
    let mut end = 0;
    let mut i = 0;
    while let Some(next) = prefix_end(path, end) {
        end = next;
        let found = meta(src, &path[..end], cancel)?.ok_or(unavailable(Reason::Missing))?;
        let found = trust(
            found,
            PathKind::Directory,
            if end == path.len() { Some(m) } else { None },
        )?;
        if pass_b {
            if !same_pair(table, i * 16, found) {
                return Err(changed());
            }
        } else {
            put_pair(table, i * 16, found);
        }
        i += 1;
    }
    Ok(())
}

fn outer_trim(bytes: &[u8]) -> &[u8] {
    let outer = |b: u8| hws(b) || b == b'\n';
    let start = bytes.iter().position(|b| !outer(*b)).unwrap_or(bytes.len());
    let end = bytes
        .iter()
        .rposition(|b| !outer(*b))
        .map_or(start, |i| i + 1);
    &bytes[start..end]
}
fn control_tokens(bytes: &[u8]) -> impl Iterator<Item = &[u8]> {
    bytes
        .split(|b| hws(*b) || *b == b'\n')
        .filter(|x| !x.is_empty())
}
fn controller_flags(bytes: &[u8]) -> Parsed<u8> {
    let mut bits = 0;
    for (index, word) in control_tokens(bytes).enumerate() {
        if index >= 64 || word.len() > 64 {
            return Err(Reason::TooLarge);
        }
        if !word.first().is_some_and(u8::is_ascii_alphabetic)
            || !word.iter().all(|b| b.is_ascii_alphanumeric() || *b == b'_')
        {
            return Err(Reason::Malformed);
        }
        if control_tokens(bytes).take(index).any(|x| x == word) {
            return Err(Reason::Ambiguous);
        }
        match word {
            b"memory" => bits |= MEM,
            b"cpu" => bits |= CPU,
            _ => {}
        }
    }
    Ok(bits)
}
fn domain(bytes: &[u8]) -> Parsed<()> {
    match outer_trim(bytes) {
        b"domain" => Ok(()),
        b"threaded" | b"domain threaded" | b"domain invalid" | b"domain (invalid)" => {
            Err(Reason::UnsupportedHierarchy)
        }
        _ => Err(Reason::Malformed),
    }
}
fn memory_limit(bytes: &[u8]) -> Parsed<Option<u64>> {
    let word = outer_trim(bytes);
    if word == b"max" {
        Ok(None)
    } else {
        decimal(word).map(Some)
    }
}
fn memory_current(bytes: &[u8]) -> Parsed<u64> {
    decimal(outer_trim(bytes))
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CpuLimit {
    quota: Option<u64>,
    period: u64,
}
fn cpu_limit(bytes: &[u8]) -> Parsed<CpuLimit> {
    let mut w = control_tokens(bytes);
    let q = w.next().ok_or(Reason::Malformed)?;
    let p = w.next().ok_or(Reason::Malformed)?;
    if w.next().is_some() || (!is_decimal(q) && q != b"max") || !is_decimal(p) {
        return Err(Reason::Malformed);
    }
    let quota = if q == b"max" { None } else { Some(decimal(q)?) };
    let period = decimal(p)?;
    if quota == Some(0) || period == 0 {
        return Err(Reason::Malformed);
    }
    Ok(CpuLimit { quota, period })
}
fn affinity_list(bytes: &[u8]) -> Parsed<(&[u8], u32)> {
    const KEY: &[u8] = b"Cpus_allowed_list";
    let line = unique_line(bytes, |l| is_field_line(l, KEY))?;
    let raw = trim_start_hws(line)
        .strip_prefix(KEY)
        .and_then(|x| x.strip_prefix(b":"))
        .ok_or(Reason::Malformed)?;
    let mut parts = tokens(raw);
    let field = parts.next().ok_or(Reason::Malformed)?;
    if parts.next().is_some() {
        return Err(Reason::Malformed);
    }
    if field.len() > AFFINITY_CAP {
        return Err(Reason::TooLarge);
    }
    let mut previous = None;
    let mut total = 0u64;
    for term in field.split(|b| *b == b',') {
        let mut ends = term.split(|b| *b == b'-');
        let first = ends.next().ok_or(Reason::Malformed)?;
        let last = ends.next().unwrap_or(first);
        if ends.next().is_some() || !is_decimal(first) || !is_decimal(last) {
            return Err(Reason::Malformed);
        }
        let a = decimal(first)?;
        let b = decimal(last)?;
        if a > u64::from(u32::MAX) || b > u64::from(u32::MAX) {
            return Err(Reason::Overflow);
        }
        if b < a || previous.is_some_and(|p| a <= p) {
            return Err(Reason::Malformed);
        }
        previous = Some(b);
        total = total.checked_add(b - a + 1).ok_or(Reason::Overflow)?;
    }
    let count = u32::try_from(total).map_err(|_| Reason::Overflow)?;
    if count == 0 {
        return Err(Reason::Malformed);
    }
    Ok((field, count))
}
fn field_path(path: &mut [u8], directory: usize, name: &[u8]) -> H<usize> {
    let delim = usize::from(directory != 1);
    let n = directory
        .checked_add(delim)
        .and_then(|x| x.checked_add(name.len()))
        .ok_or(ReadFailure::Invariant)?;
    if n > PATH_CAP {
        return large();
    }
    if delim != 0 {
        path[directory] = b'/';
    }
    path[directory + delim..n].copy_from_slice(name);
    Ok(n)
}
fn directory_path(out: &mut [u8], mount: &[u8], member: &[u8], end: usize) -> H<usize> {
    let suffix = &member[..end];
    let relative = if suffix == b"/" {
        b"".as_slice()
    } else if mount == b"/" {
        &suffix[1..]
    } else {
        suffix
    };
    let n = mount
        .len()
        .checked_add(relative.len())
        .ok_or(ReadFailure::Invariant)?;
    if n > PATH_CAP {
        return large();
    }
    out[..mount.len()].copy_from_slice(mount);
    out[mount.len()..n].copy_from_slice(relative);
    Ok(n)
}
struct Record<'a> {
    b: &'a mut [u8],
    pass_b: bool,
}
impl Record<'_> {
    fn identity(&mut self, slot: u8, meta: Option<PathMeta>) -> H<()> {
        let mask = 1u8 << slot;
        let valid = self.b[129] & mask != 0;
        if self.pass_b || valid {
            if !valid {
                return Ok(());
            }
            let present = self.b[128] & mask != 0;
            if present != meta.is_some()
                || meta.is_some_and(|m| !same_pair(self.b, slot as usize * 16, m))
            {
                return Err(changed());
            }
        } else {
            self.b[129] |= mask;
            if let Some(m) = meta {
                self.b[128] |= mask;
                put_pair(self.b, slot as usize * 16, m);
            }
        }
        Ok(())
    }
    fn flags(&mut self, available: u8, enabled: u8) -> u8 {
        if self.pass_b {
            (self.b[130] ^ available) | (self.b[131] ^ enabled)
        } else {
            self.b[130] = available;
            self.b[131] = enabled;
            0
        }
    }
    fn prefix(&mut self, end: usize) -> H<()> {
        let end = u16::try_from(end).map_err(|_| ReadFailure::Invariant)?;
        if self.pass_b {
            if get16(self.b, 134) != end {
                return Err(changed());
            }
        } else {
            put16(self.b, 134, end);
        }
        Ok(())
    }
    fn memory(&mut self, tag: u8, limit: u64, remaining: u64) -> Parsed<u64> {
        if self.pass_b {
            let old = self.b[132];
            if old != 0 && (old != tag || get64(self.b, 136) != limit) {
                return Err(Reason::Changed);
            }
            Ok(if tag == 3 && old == 3 {
                remaining.min(get64(self.b, 160))
            } else {
                remaining
            })
        } else {
            self.b[132] = tag;
            put64(self.b, 136, limit);
            put64(self.b, 160, remaining);
            Ok(remaining)
        }
    }
    fn cpu(&mut self, tag: u8, quota: u64, period: u64) -> Parsed<()> {
        if self.pass_b {
            let old = self.b[133];
            if old != 0
                && (old != tag || get64(self.b, 144) != quota || get64(self.b, 152) != period)
            {
                return Err(Reason::Changed);
            }
        } else {
            self.b[133] = tag;
            put64(self.b, 144, quota);
            put64(self.b, 152, period);
        }
        Ok(())
    }
}
const _: () = assert!(std::mem::size_of::<PathMeta>() <= 32);
struct Visit<'a, 'b, S> {
    src: &'a mut S,
    path: &'a mut [u8],
    file: &'a mut [u8],
    record: Record<'b>,
    dir: usize,
    mount: Mount,
    cancel: &'a AtomicBool,
}
impl<S: Source> Visit<'_, '_, S> {
    fn dir_check(&mut self) -> H<()> {
        let m = meta(self.src, &self.path[..self.dir], self.cancel)?
            .ok_or(unavailable(Reason::Missing))?;
        self.record.identity(
            ROOT_DEV,
            Some(trust(m, PathKind::Directory, Some(self.mount))?),
        )
    }
    fn metadata(&mut self, slot: u8, name: &[u8]) -> H<(usize, Option<PathMeta>)> {
        self.dir_check()?;
        self.field_metadata(slot, name)
    }
    fn field_metadata(&mut self, slot: u8, name: &[u8]) -> H<(usize, Option<PathMeta>)> {
        let end = field_path(self.path, self.dir, name)?;
        let id = meta(self.src, &self.path[..end], self.cancel)?;
        let id = id
            .map(|x| trust(x, PathKind::File, Some(self.mount)))
            .transpose()?;
        self.record.identity(slot, id)?;
        Ok((end, id))
    }
    fn absent(&mut self, slot: u8, name: &[u8]) -> H<()> {
        let (_, id) = self.metadata(slot, name)?;
        if id.is_some() {
            Err(incomplete())
        } else {
            Ok(())
        }
    }
    fn required_meta(&mut self, slot: u8, name: &[u8]) -> H<()> {
        let (_, m) = self.metadata(slot, name)?;
        if m.is_none() {
            Err(unavailable(Reason::Missing))
        } else {
            Ok(())
        }
    }
    fn required<T>(
        &mut self,
        slot: u8,
        name: &[u8],
        parse: impl FnOnce(&[u8]) -> Parsed<T>,
    ) -> H<T> {
        let (end, id) = self.metadata(slot, name)?;
        let id = id.ok_or(unavailable(Reason::Missing))?;
        let bytes = checked_control(self.src, &self.path[..end], id, self.file, self.cancel)?;
        let result = known(parse(bytes));
        self.dir_check()?;
        read_cancel(self.cancel)?;
        result
    }
    fn controller<T>(
        &mut self,
        slot: u8,
        name: &[u8],
        enabled: bool,
        parse: impl FnOnce(&[u8]) -> Parsed<T>,
    ) -> H<Parsed<Option<T>>> {
        // Wrong mount or symlink is a common topology failure. Ordinary
        // unavailable/changed controller evidence is dimension-specific.
        self.dir_check()?;
        let probe = (|| -> H<Option<T>> {
            let (end, id) = self.field_metadata(slot, name)?;
            match (enabled, id) {
                (false, None) => Ok(None),
                (false, Some(_)) => Err(changed()),
                (true, None) => Err(unavailable(Reason::Missing)),
                (true, Some(id)) => {
                    let bytes =
                        checked_control(self.src, &self.path[..end], id, self.file, self.cancel)?;
                    let value = known(parse(bytes));
                    read_cancel(self.cancel)?;
                    value.map(Some)
                }
            }
        })();
        if matches!(probe, Err(ReadFailure::Cancelled | ReadFailure::Invariant)) {
            return probe.map(Ok);
        }
        // Current directory identity is shared topology, not an isolated
        // controller error. Do not demote it into a per-dimension result.
        self.dir_check()?;
        match probe {
            Ok(v) => Ok(Ok(v)),
            Err(ReadFailure::Unavailable(Reason::IncompleteHierarchy)) => Err(incomplete()),
            Err(ReadFailure::Unavailable(r)) => Ok(Err(r)),
            Err(e) => Err(e),
        }
    }
}
#[derive(Clone, Copy, Debug)]
struct Group {
    error: Option<Reason>,
    active: bool,
    min: Option<u64>,
}
impl Group {
    fn error(&mut self, r: Reason) {
        if self.error.is_none() {
            self.error = Some(r);
        }
    }
    fn add(&mut self, x: u64) {
        self.min = Some(self.min.map_or(x, |p| p.min(x)));
    }
    fn fact(self) -> FactEvidence {
        if let Some(r) = self.error {
            return (Fact::Unknown, r);
        }
        if let Some(x) = self.min {
            return (Fact::Known(x), Reason::Measured);
        }
        (
            Fact::NotApplicable,
            if self.active {
                Reason::ExplicitUnlimited
            } else {
                Reason::ControllerInactive
            },
        )
    }
}
#[derive(Clone, Copy, Debug)]
struct Workers {
    error: Option<Reason>,
    quota: Option<u64>,
    affinity: u32,
}
impl Workers {
    fn error(&mut self, r: Reason) {
        if self.error.is_none() {
            self.error = Some(r);
        }
    }
    fn add_quota(&mut self, x: u64) {
        self.quota = Some(self.quota.map_or(x, |p| p.min(x)));
    }
    fn fact(self, h: Fact<u32>) -> (Fact<u32>, Reason) {
        if let Some(r) = self.error {
            return (Fact::Unknown, r);
        }
        if let Fact::Known(hint) = h {
            let base = u64::from(hint.min(self.affinity));
            return (
                Fact::Known(self.quota.map_or(base, |q| q.min(base)) as u32),
                Reason::Measured,
            );
        }
        (Fact::Unknown, Reason::UnsupportedProvider)
    }
}
fn group_values(
    group: &mut Group,
    record: &mut Record<'_>,
    active: bool,
    max: Parsed<Option<Option<u64>>>,
    current: Parsed<Option<u64>>,
) {
    let v = (|| -> Parsed<()> {
        let max = max?;
        let current = current?;
        match (active, max, current) {
            (false, None, None) => {
                record.memory(1, 0, 0)?;
            }
            (true, Some(None), Some(_)) => {
                group.active = true;
                record.memory(2, 0, 0)?;
            }
            (true, Some(Some(limit)), Some(used)) => {
                group.active = true;
                let remaining = record.memory(3, limit, limit.saturating_sub(used))?;
                group.add(remaining);
            }
            _ => return Err(Reason::Changed),
        }
        Ok(())
    })();
    if let Err(r) = v {
        group.error(r);
    }
}
fn worker_values(
    workers: &mut Workers,
    record: &mut Record<'_>,
    active: bool,
    cpu: Parsed<Option<CpuLimit>>,
) {
    let v = (|| -> Parsed<()> {
        match (active, cpu?) {
            (false, None) => record.cpu(1, 0, 0)?,
            (
                true,
                Some(CpuLimit {
                    quota: None,
                    period,
                }),
            ) => record.cpu(2, 0, period)?,
            (
                true,
                Some(CpuLimit {
                    quota: Some(q),
                    period,
                }),
            ) => {
                record.cpu(3, q, period)?;
                workers.add_quota((q / period).max(1));
            }
            _ => return Err(Reason::Changed),
        }
        Ok(())
    })();
    if let Err(r) = v {
        workers.error(r);
    }
}

struct Walk<'a> {
    mount: Mount,
    mountpoint: &'a [u8],
    member: &'a [u8],
    path: &'a mut [u8],
    file: &'a mut [u8],
    records: &'a mut [u8],
    prefix: &'a mut [u8],
    cancel: &'a AtomicBool,
}
impl Walk<'_> {
    // Verify the whole already-established prefix chain at pass boundaries.
    // During each control operation we recheck its current directory and
    // actual file identity, not every historical prefix on every file read.
    fn recheck_chain(&mut self, src: &mut impl Source) -> H<()> {
        prefixes(
            src,
            self.mountpoint,
            self.prefix,
            true,
            self.mount,
            self.cancel,
        )?;
        let mut end = 0;
        let mut n = 0usize;
        while let Some(next) = prefix_end(self.member, end) {
            end = next;
            let pathlen = directory_path(self.path, self.mountpoint, self.member, end)?;
            let found = meta(src, &self.path[..pathlen], self.cancel)?
                .ok_or(unavailable(Reason::Missing))?;
            let found = trust(found, PathKind::Directory, Some(self.mount))?;
            let record = Record {
                b: &mut self.records[n * SLOT..(n + 1) * SLOT],
                pass_b: true,
            };
            if record.b[129] & 1 == 0 || !same_pair(record.b, 0, found) {
                return Err(changed());
            }
            n += 1;
        }
        Ok(())
    }
    fn walk(
        &mut self,
        src: &mut impl Source,
        pass_b: bool,
        group: &mut Group,
        workers: &mut Workers,
    ) -> H<u32> {
        let mut end = 0;
        let mut n = 0usize;
        let mut parent_enabled = 0;
        // Build A's chain in order, and verify all known A identities
        // before opening any B control files.
        if pass_b {
            self.recheck_chain(src)?;
        } else {
            prefixes(
                src,
                self.mountpoint,
                self.prefix,
                false,
                self.mount,
                self.cancel,
            )?;
        }
        while let Some(next) = prefix_end(self.member, end) {
            read_cancel(self.cancel)?;
            end = next;
            let pathlen = directory_path(self.path, self.mountpoint, self.member, end)?;
            let record = Record {
                b: &mut self.records[n * SLOT..(n + 1) * SLOT],
                pass_b,
            };
            let mut visit = Visit {
                src,
                path: self.path,
                file: self.file,
                record,
                dir: pathlen,
                mount: self.mount,
                cancel: self.cancel,
            };
            visit.record.prefix(end)?;
            visit.dir_check()?;
            // Root proof uses metadata only for procs, never its contents.
            if n == 0 {
                visit.absent(TYPE_ID, b"cgroup.type")?;
                visit.required_meta(PROCS_ID, b"cgroup.procs")?;
                visit.absent(MAX_ID, b"memory.max")?;
                visit.absent(CURRENT_ID, b"memory.current")?;
                visit.absent(CPU_ID, b"cpu.max")?;
            } else {
                visit.required(TYPE_ID, b"cgroup.type", domain)?;
            }
            let available = visit.required(LIST_ID, b"cgroup.controllers", controller_flags)?;
            let enabled =
                visit.required(SUBTREE_ID, b"cgroup.subtree_control", controller_flags)?;
            let mut mismatched = (enabled & !available) | visit.record.flags(available, enabled);
            if n != 0 {
                mismatched |= available ^ parent_enabled;
            }
            if n != 0 && end == self.member.len() {
                mismatched |= enabled & MEM;
            }
            if mismatched & MEM != 0 {
                group.error(Reason::Changed);
            }
            if mismatched & CPU != 0 {
                workers.error(Reason::Changed);
            }
            if n != 0 {
                let memory_enabled = parent_enabled & MEM != 0;
                let max = visit.controller(MAX_ID, b"memory.max", memory_enabled, memory_limit)?;
                let current = visit.controller(
                    CURRENT_ID,
                    b"memory.current",
                    memory_enabled,
                    memory_current,
                )?;
                group_values(group, &mut visit.record, memory_enabled, max, current);
                let cpu_enabled = parent_enabled & CPU != 0;
                let max_cpu = visit.controller(CPU_ID, b"cpu.max", cpu_enabled, cpu_limit)?;
                worker_values(workers, &mut visit.record, cpu_enabled, max_cpu);
            } else {
                group_values(group, &mut visit.record, false, Ok(None), Ok(None));
                worker_values(workers, &mut visit.record, false, Ok(None));
            }
            visit.dir_check()?;
            parent_enabled = enabled;
            n += 1;
        }
        self.recheck_chain(src)?;
        Ok(n as u32)
    }
}

fn optional<T>(r: H<T>) -> H<Parsed<T>> {
    match r {
        Ok(v) => Ok(Ok(v)),
        Err(ReadFailure::Unavailable(r)) => Ok(Err(r)),
        Err(e) => Err(e),
    }
}
fn sampled_hint(f: Fact<u32>, workers: &mut Workers) -> Option<u32> {
    match f {
        Fact::Known(n) if n > 0 => Some(n),
        _ => {
            workers.error(Reason::UnsupportedProvider);
            None
        }
    }
}
fn affinity_sample(
    src: &mut impl Source,
    file: &mut [u8],
    saved: &mut [u8],
    expected: Option<(usize, u32)>,
    cancel: &AtomicBool,
) -> H<Parsed<(usize, u32)>> {
    let result = (|| -> H<(usize, u32)> {
        let bytes = proc_read(src, ProcFile::ThreadStatus, file, cancel)?;
        let (word, count) = known(affinity_list(bytes))?;
        read_cancel(cancel)?;
        if let Some((len, old)) = expected {
            if len != word.len() || old != count || &saved[..len] != word {
                return Err(changed());
            }
        } else {
            saved[..word.len()].copy_from_slice(word);
        }
        Ok((word.len(), count))
    })();
    optional(result)
}
fn same_membership(
    src: &mut impl Source,
    file: &mut [u8],
    kind: ProcFile,
    expected: &[u8],
    cancel: &AtomicBool,
) -> H<()> {
    let bytes = proc_read(src, kind, file, cancel)?;
    if known_membership(bytes)? != expected {
        return Err(changed());
    }
    read_cancel(cancel)
}
fn known_membership(bytes: &[u8]) -> H<&[u8]> {
    membership(bytes)
}
#[derive(Clone, Copy)]
struct HierarchyEvidence {
    group: FactEvidence,
    workers: (Fact<u32>, Reason),
    ancestors: u32,
    hint: Fact<u32>,
}
fn topology(
    src: &mut impl Source,
    s: &mut Scratch<'_>,
    new_hint: &mut Option<Fact<u32>>,
    cancel: &AtomicBool,
) -> H<HierarchyEvidence> {
    let bytes = proc_read(src, ProcFile::SelfMembership, s.file, cancel)?;
    let member = membership(bytes)?;
    let len = member.len();
    s.membership[..len].copy_from_slice(member);
    let member = &s.membership[..len];
    same_membership(src, s.file, ProcFile::ThreadMembership, member, cancel)?;
    let mount_a = proc_read(src, ProcFile::MountInfo, s.mount_a, cancel)?;
    let mount = mountinfo(mount_a, s.mountpoint, s.decode, s.ids, cancel)?;
    let mountpoint = &s.mountpoint[..mount.len];

    let mut group = Group {
        error: None,
        active: false,
        min: None,
    };
    let mut workers = Workers {
        error: None,
        quota: None,
        affinity: 0,
    };
    let mut walker = Walk {
        mount,
        mountpoint,
        member,
        path: s.path,
        file: s.file,
        records: s.records,
        prefix: s.prefix,
        cancel,
    };
    let ancestors = walker.walk(src, false, &mut group, &mut workers)?;
    let affinity_a = match affinity_sample(src, walker.file, s.affinity, None, cancel)? {
        Ok(pair) => Some(pair),
        Err(r) => {
            workers.error(r);
            None
        }
    };
    let hint_a = sampled_hint(hint(src, cancel)?, &mut workers);
    let hint_b = sampled_hint(hint(src, cancel)?, &mut workers);
    let worker_hint = match (hint_a, hint_b) {
        (Some(a), Some(b)) => Fact::Known(a.min(b)),
        _ => Fact::Unknown,
    };
    *new_hint = Some(worker_hint);
    match affinity_sample(src, walker.file, s.affinity, affinity_a, cancel)? {
        Ok((_, count)) => workers.affinity = count,
        Err(r) => workers.error(r),
    }
    if walker.walk(src, true, &mut group, &mut workers)? != ancestors {
        return Err(changed());
    }
    let mount_b = proc_read(src, ProcFile::MountInfo, s.mount_b, cancel)?;
    // Validate a changed snapshot independently, before classifying a valid mismatch.
    if mount_a != mount_b {
        mountinfo(mount_b, walker.path, s.decode, s.ids, cancel)?;
        return Err(changed());
    }
    same_membership(src, walker.file, ProcFile::ThreadMembership, member, cancel)?;
    same_membership(src, walker.file, ProcFile::SelfMembership, member, cancel)?;
    read_cancel(cancel)?;
    Ok(HierarchyEvidence {
        group: group.fact(),
        workers: workers.fact(worker_hint),
        ancestors,
        hint: worker_hint,
    })
}
const _: () = assert!(
    std::mem::size_of::<Scratch<'_>>()
        + std::mem::size_of::<Walk<'_>>()
        + std::mem::size_of::<Visit<'_, '_, Actual>>()
        + std::mem::size_of::<Record<'_>>()
        + std::mem::size_of::<MountRow<'_>>()
        + std::mem::size_of::<Mount>()
        + std::mem::size_of::<PathMeta>() * 8
        + std::mem::size_of::<HierarchyEvidence>()
        + std::mem::size_of::<LinuxObservationV1>()
        + std::mem::size_of::<Group>()
        + std::mem::size_of::<Workers>()
        + LEVELS
        + 512
        <= 4096
);
pub(crate) fn sample(
    report: LinuxObservationV1,
    workspace: &mut [u8],
    cancel: &AtomicBool,
) -> Report<LinuxObservationV1> {
    sample_with(&mut Actual, report, workspace, cancel)
}
fn sample_with(
    src: &mut impl Source,
    mut report: LinuxObservationV1,
    workspace: &mut [u8],
    cancel: &AtomicBool,
) -> Report<LinuxObservationV1> {
    check_cancel(cancel)?;
    let mut new_hint = None;
    let scratch = Scratch::new(workspace, cancel);
    let result = match scratch {
        Ok(mut s) => topology(src, &mut s, &mut new_hint, cancel),
        Err(e) => Err(e),
    };
    check_cancel(cancel)?;
    match result {
        Ok(value) => {
            (
                report.facts.process_group_remaining,
                report.evidence.process_group,
            ) = value.group;
            (report.facts.workers_available, report.evidence.workers) = value.workers;
            report.evidence.cgroup_ancestors = value.ancestors;
            report.evidence.full_hierarchy = true;
            report.evidence.std_worker_hint = value.hint;
        }
        Err(ReadFailure::Unavailable(reason)) => {
            report.facts.process_group_remaining = Fact::Unknown;
            report.facts.workers_available = Fact::Unknown;
            report.evidence.process_group = reason;
            report.evidence.workers = reason;
            report.evidence.cgroup_ancestors = 0;
            report.evidence.full_hierarchy = false;
            if let Some(h) = new_hint {
                report.evidence.std_worker_hint = h;
            }
        }
        Err(ReadFailure::Invariant) => return Err(probe_error(LinuxProbeErrorCodeV1::Invariant)),
        Err(ReadFailure::Cancelled) => return Err(probe_error(LinuxProbeErrorCodeV1::Cancelled)),
    }
    check_cancel(cancel)?;
    Ok(report)
}

#[cfg(test)]
mod independent_hierarchy;
