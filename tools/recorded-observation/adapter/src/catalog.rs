//! Application deployment authority, not a value selected inside a recording.
//! Changing the independent deployment pin requires an operator-reviewed build.
use super::{Case, Pin, refuse};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Read},
    path::Path,
};

const MAX_CATALOG: usize = 4096;
#[derive(Clone, Copy)]
pub(super) struct Deployment {
    pub(super) issuer: &'static str,
    pub(super) revision: u32,
    pub(super) digest: &'static str,
}
// Separate operator-controlled build input, never sourced from a recording.
include!("../../authority/deployed.rs");
const LAYOUT: [(&str, usize); 8] = [
    ("record.json", 8192),
    ("source.physics", 65536),
    ("target.ruaw", 65536),
    ("raw/result.json", 65536),
    ("raw/audit.csv", 4194304),
    ("raw/waveforms.csv", 4194304),
    ("voltage.csv", 1048576),
    ("current.csv", 1048576),
];
/// Immutable deployment-approved catalog. No unchecked constructor, pointer from
/// project metadata, caller-supplied expected digest, or registration API.
pub struct AuthorizedCatalog {
    pub(super) deployment: Deployment,
    profiles: [Option<Vec<Pin>>; 2],
}
impl AuthorizedCatalog {
    pub fn load(path: &Path) -> io::Result<Self> {
        let m = fs::symlink_metadata(path)?;
        if !m.file_type().is_file() || m.len() > MAX_CATALOG as u64 {
            return Err(refuse("catalog file"));
        }
        let mut bytes = Vec::new();
        fs::File::open(path)?
            .take(MAX_CATALOG as u64 + 1)
            .read_to_end(&mut bytes)?;
        Self::admit(&bytes)
    }
    fn admit(b: &[u8]) -> io::Result<Self> {
        Self::admit_for(b, ACTIVE)
    }
    fn admit_for(b: &[u8], deployment: Deployment) -> io::Result<Self> {
        if b.len() > MAX_CATALOG || format!("{:x}", Sha256::digest(b)) != deployment.digest {
            return Err(refuse("catalog release not approved"));
        }
        Self::decode(b, deployment)
    }
    fn decode(b: &[u8], deployment: Deployment) -> io::Result<Self> {
        if b.len() > MAX_CATALOG || !b.is_ascii() {
            return Err(refuse("catalog encoding"));
        }
        let t = std::str::from_utf8(b).map_err(|_| refuse("catalog encoding"))?;
        let mut lines = t
            .strip_suffix('\n')
            .ok_or(refuse("catalog terminal LF"))?
            .split('\n');
        for wanted in [
            "RUAT-RECORD-CATALOG\t1",
            &format!("issuer\t{}", deployment.issuer),
            &format!("revision\t{}", deployment.revision),
        ] {
            if lines.next() != Some(wanted) {
                return Err(refuse("catalog header"));
            }
        }
        let mut profiles: [Option<Vec<Pin>>; 2] = [None, None];
        let mut previous = None;
        while let Some(h) = lines.next() {
            let i = match h {
                "case\trc\t201" => 0,
                "case\trlc\t3001" => 1,
                _ => return Err(refuse("case descriptor")),
            };
            if previous.is_some_and(|p| p >= i) {
                return Err(refuse("duplicate or unordered case"));
            }
            previous = Some(i);
            let mut pins = Vec::with_capacity(LAYOUT.len());
            for (path, limit) in LAYOUT {
                let mut parts = lines.next().ok_or(refuse("missing file"))?.split('\t');
                if parts.next() != Some("file") || parts.next() != Some(path) {
                    return Err(refuse("unexpected owned file"));
                }
                let size = parts.next().ok_or(refuse("length"))?;
                if size.len() > 8
                    || size.starts_with('0')
                    || !size.bytes().all(|x| x.is_ascii_digit())
                {
                    return Err(refuse("noncanonical length"));
                }
                let bytes = size.parse::<usize>().map_err(|_| refuse("length"))?;
                let digest = parts.next().ok_or(refuse("digest"))?;
                if bytes == 0
                    || bytes > limit
                    || digest.len() != 64
                    || !digest
                        .bytes()
                        .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
                    || parts.next().is_some()
                {
                    return Err(refuse("invalid bounded pin"));
                }
                pins.push(Pin {
                    path,
                    bytes,
                    digest: digest.into(),
                });
            }
            profiles[i] = Some(pins);
        }
        if previous.is_none() {
            return Err(refuse("empty catalog"));
        }
        Ok(Self {
            profiles,
            deployment,
        })
    }
    pub(super) fn pins(&self, c: Case) -> io::Result<&[Pin]> {
        self.profiles[match c {
            Case::Rc => 0,
            Case::Rlc => 1,
        }]
        .as_deref()
        .ok_or(refuse("profile not enrolled"))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const GOOD: &str = include_str!("../../authority/catalog-v2.tsv");
    #[test]
    fn authenticated_catalog_only() {
        assert!(AuthorizedCatalog::admit(GOOD.as_bytes()).is_ok());
        let changed = GOOD.replacen("1087a", "2087a", 1);
        assert!(AuthorizedCatalog::decode(changed.as_bytes(), ACTIVE).is_ok());
        assert!(AuthorizedCatalog::admit(changed.as_bytes()).is_err());
        let small = GOOD.split("case\trlc").next().unwrap();
        assert!(
            AuthorizedCatalog::decode(small.as_bytes(), ACTIVE)
                .unwrap()
                .pins(Case::Rlc)
                .is_err()
        );
        assert!(AuthorizedCatalog::admit(small.as_bytes()).is_err());
    }
    #[test]
    fn deployment_rotation_can_remove_a_case_but_never_roll_back_implicitly() {
        // Independent test policy only. This is not a selectable CLI option.
        let rc_only = GOOD
            .split("case\trlc")
            .next()
            .unwrap()
            .replace("revision\t2", "revision\t3");
        let next = Deployment {
            issuer: ACTIVE.issuer,
            revision: 3,
            digest: "b829e929b59a2279587dbca6cc0c5e01077b91603f404c04ced760af65967164",
        };
        let admitted = AuthorizedCatalog::admit_for(rc_only.as_bytes(), next).unwrap();
        assert!(admitted.pins(Case::Rc).is_ok());
        assert!(admitted.pins(Case::Rlc).is_err());
        assert!(AuthorizedCatalog::admit_for(GOOD.as_bytes(), next).is_err());
        assert!(AuthorizedCatalog::admit(rc_only.as_bytes()).is_err());
    }
    #[test]
    fn internal_decoder_is_bounded_and_canonical() {
        for (from, to) in [
            ("revision\t2", "revision\t1"),
            ("issuer\tRUAT", "issuer\tuser"),
            ("case\trlc\t3001", "case\trc\t201"),
            ("source.physics", "target.ruaw"),
            ("1622", "01622"),
            ("1622", "99999999"),
            ("1087a", "1087A"),
            ("raw/audit.csv", "other"),
            ("429ae", "42 ae"),
            ("case\trc\t201", "case\trc\t202"),
        ] {
            let b = GOOD.replacen(from, to, 1);
            assert_ne!(b, GOOD);
            assert!(
                AuthorizedCatalog::decode(b.as_bytes(), ACTIVE).is_err(),
                "{from}"
            )
        }
        for b in [
            format!("{GOOD}\n"),
            GOOD.trim_end().into(),
            GOOD.replace('\n', "\r\n"),
            format!("{GOOD}unknown\n"),
            "x".repeat(MAX_CATALOG + 1),
        ] {
            assert!(AuthorizedCatalog::decode(b.as_bytes(), ACTIVE).is_err())
        }
    }
}
