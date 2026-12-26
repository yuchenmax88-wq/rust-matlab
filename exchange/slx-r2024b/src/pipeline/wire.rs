//! Closed content-type and relationship tables. No model content or target resolution.
use super::{
    Profile,
    opc_token::{self, Document, Element},
    wire_expected::{CONFIG, DEFAULT, DIAGRAM, OVERRIDE, ROOT},
};
use std::collections::BTreeSet;

#[derive(Debug, Eq, PartialEq)]
pub(super) struct Error {
    pub(super) class: &'static str,
    pub(super) part: &'static str,
    pub(super) at: usize,
    pub(super) reason: &'static str,
}
type Result<T> = std::result::Result<T, Error>;
fn no(class: &'static str, part: &'static str, at: usize, reason: &'static str) -> Error {
    Error {
        class,
        part,
        at,
        reason,
    }
}
fn parse<'a>(
    data: &'a [u8],
    class: &'static str,
    part: &'static str,
    root: &str,
    ns: &str,
) -> Result<Document<'a>> {
    let d = opc_token::parse(data).map_err(|p| no(class, part, p.at, p.reason))?;
    if d.declaration.is_none()
        || d.root.name.text != root
        || d.root.closing.is_none()
        || d.root.attrs.len() != 1
        || d.root.attrs[0].name.text != "xmlns"
        || d.root.attrs[0].value.text != ns
    {
        return Err(no(
            class,
            part,
            d.root.opening.start,
            "closed-document-root",
        ));
    }
    Ok(d)
}
fn vals<'a, const N: usize>(
    c: &Element<'a>,
    keys: [&str; N],
    class: &'static str,
    part: &'static str,
) -> Result<[&'a str; N]> {
    if c.closing.is_some() || c.attrs.len() != N {
        return Err(no(class, part, c.opening.start, "closed-entry-attributes"));
    }
    let mut out = [""; N];
    for (v, key) in out.iter_mut().zip(keys) {
        *v = c
            .attrs
            .iter()
            .find(|a| a.name.text == key)
            .map(|a| a.value.text)
            .ok_or_else(|| no(class, part, c.opening.start, "closed-entry-attributes"))?;
    }
    Ok(out)
}
fn content(x: &[u8], profile: Profile) -> Result<()> {
    let extra = profile.windows20();
    let class = "CONTENT_TYPE";
    let part = "[Content_Types].xml";
    let d = parse(
        x,
        class,
        part,
        "Types",
        "http://schemas.openxmlformats.org/package/2006/content-types",
    )?;
    let mut defs = BTreeSet::new();
    let mut ovrs = BTreeSet::new();
    for c in &d.children {
        let (fields, want, seen) = match c.name.text {
            "Default" => (
                vals(c, ["Extension", "ContentType"], class, part)?,
                &DEFAULT[..],
                &mut defs,
            ),
            "Override" => (
                vals(c, ["PartName", "ContentType"], class, part)?,
                &OVERRIDE[..],
                &mut ovrs,
            ),
            _ => return Err(no(class, part, c.opening.start, "unknown-entry")),
        };
        let [key, value] = fields;
        if !seen.insert(key) {
            return Err(no(class, part, c.opening.start, "duplicate-key"));
        }
        let allowed_extra = extra
            && match c.name.text {
                "Default" => (key, value) == ("png", "image/png"),
                "Override" => {
                    (key, value)
                        == (
                            "/simulink/hdlParams.xml",
                            "application/vnd.mathworks.simulink.hdlparams+xml",
                        )
                }
                _ => false,
            };
        if !want.contains(&(key, value)) && !allowed_extra {
            return Err(no(
                class,
                part,
                c.opening.start,
                "unrecognized-content-type",
            ));
        }
    }
    if defs.len() != DEFAULT.len() + usize::from(extra)
        || ovrs.len() != OVERRIDE.len() + usize::from(extra)
    {
        return Err(no(
            class,
            part,
            d.root.opening.start,
            "missing-content-type",
        ));
    }
    Ok(())
}
fn relation(
    x: &[u8],
    part: &'static str,
    want: &[(&str, &str, &str)],
    extra: Option<(&str, &str, &str)>,
) -> Result<()> {
    let class = "RELATION";
    let d = parse(
        x,
        class,
        part,
        "Relationships",
        "http://schemas.openxmlformats.org/package/2006/relationships",
    )?;
    let mut ids = BTreeSet::new();
    for c in &d.children {
        if c.name.text != "Relationship" {
            return Err(no(class, part, c.opening.start, "unknown-entry"));
        }
        let [id, kind, target] = vals(c, ["Id", "Type", "Target"], class, part)?;
        if !ids.insert(id) {
            return Err(no(
                class,
                part,
                c.opening.start,
                "duplicate-relationship-id",
            ));
        }
        if !want.contains(&(id, kind, target)) && extra != Some((id, kind, target)) {
            return Err(no(
                class,
                part,
                c.opening.start,
                "unrecognized-relationship",
            ));
        }
    }
    if ids.len() != want.len() + usize::from(extra.is_some()) {
        return Err(no(
            class,
            part,
            d.root.opening.start,
            "missing-relationship",
        ));
    }
    Ok(())
}
// These tokens prove table equality only; semantic links have not been checked.
pub(super) struct CheckedPackage(Profile);
pub(super) struct CheckedLinkTables(());
#[cfg(test)]
pub(super) fn check_package(types: &[u8], root: &[u8]) -> Result<CheckedPackage> {
    check_package_profile(types, root, Profile::Legacy18)
}
pub(super) fn check_package_profile(
    types: &[u8],
    root: &[u8],
    profile: Profile,
) -> Result<CheckedPackage> {
    content(types, profile)?;
    relation(
        root,
        "_rels/.rels",
        &ROOT,
        (profile.windows20()).then_some((
            "Thumbnail",
            "http://schemas.openxmlformats.org/package/2006/relationships/metadata/thumbnail",
            "metadata/thumbnail.png",
        )),
    )?;
    Ok(CheckedPackage(profile))
}
pub(super) fn check_link_tables(
    pkg: CheckedPackage,
    diagram: &[u8],
    config: &[u8],
) -> Result<CheckedLinkTables> {
    relation(
        diagram,
        "simulink/_rels/blockdiagram.xml.rels",
        &DIAGRAM,
        (pkg.0.windows20()).then_some((
            "hdlParams",
            "http://schemas.mathworks.com/simulink/2021/relationships/hdlParams",
            "hdlParams.xml",
        )),
    )?;
    relation(
        config,
        "simulink/_rels/configSetInfo.xml.rels",
        &CONFIG,
        None,
    )?;
    Ok(CheckedLinkTables(()))
}

#[cfg(test)]
mod source_only_profile_tests {
    use super::*;
    const DECL: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes" ?>"#;
    fn types(extra: bool) -> String {
        let mut s = format!(
            "{DECL}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">"
        );
        for (extension, content) in DEFAULT {
            s.push_str(&format!(
                "<Default Extension=\"{extension}\" ContentType=\"{content}\"/>"
            ));
        }
        for (part, content) in OVERRIDE {
            s.push_str(&format!(
                "<Override PartName=\"{part}\" ContentType=\"{content}\"/>"
            ));
        }
        if extra {
            s.push_str("<Default Extension=\"png\" ContentType=\"image/png\"/><Override PartName=\"/simulink/hdlParams.xml\" ContentType=\"application/vnd.mathworks.simulink.hdlparams+xml\"/>");
        }
        s.push_str("</Types>");
        s
    }
    fn relations(main: &[(&str, &str, &str)], extra: Option<(&str, &str, &str)>) -> String {
        let mut s = format!(
            "{DECL}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">"
        );
        for (id, typ, target) in main.iter().copied().chain(extra) {
            s.push_str(&format!(
                "<Relationship Id=\"{id}\" Type=\"{typ}\" Target=\"{target}\"/>"
            ));
        }
        s.push_str("</Relationships>");
        s
    }
    #[test]
    fn explicit_profile_tokens_never_mix_tables() {
        let oldtypes = types(false);
        let newtypes = types(true);
        let oldroot = relations(&ROOT, None);
        let newroot = relations(
            &ROOT,
            Some((
                "Thumbnail",
                "http://schemas.openxmlformats.org/package/2006/relationships/metadata/thumbnail",
                "metadata/thumbnail.png",
            )),
        );
        let olddiagram = relations(&DIAGRAM, None);
        let newdiagram = relations(
            &DIAGRAM,
            Some((
                "hdlParams",
                "http://schemas.mathworks.com/simulink/2021/relationships/hdlParams",
                "hdlParams.xml",
            )),
        );
        let config = relations(&CONFIG, None);
        let check =
            |p: Profile, t: &str, r: &str| check_package_profile(t.as_bytes(), r.as_bytes(), p);
        let legacy = Profile::Legacy18;
        let win = Profile::Windows20;
        assert!(
            check_link_tables(
                check(legacy, &oldtypes, &oldroot).unwrap(),
                olddiagram.as_bytes(),
                config.as_bytes()
            )
            .is_ok()
        );
        assert!(
            check_link_tables(
                check(win, &newtypes, &newroot).unwrap(),
                newdiagram.as_bytes(),
                config.as_bytes()
            )
            .is_ok()
        );
        assert!(check(legacy, &newtypes, &newroot).is_err());
        assert!(check(win, &oldtypes, &oldroot).is_err());
        assert!(check(win, &newtypes, &oldroot).is_err());
        assert!(check(win, &oldtypes, &newroot).is_err());
        assert!(
            check_link_tables(
                check(win, &newtypes, &newroot).unwrap(),
                olddiagram.as_bytes(),
                config.as_bytes()
            )
            .is_err()
        );
        assert!(
            check_link_tables(
                check(legacy, &oldtypes, &oldroot).unwrap(),
                newdiagram.as_bytes(),
                config.as_bytes()
            )
            .is_err()
        );
    }
}
