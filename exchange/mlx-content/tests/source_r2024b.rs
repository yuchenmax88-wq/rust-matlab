// Independent authored ZIP fixtures using raw DEFLATE stored blocks (not
// a second production decompressor, and never presented as MATLAB output).
use ruat::{content_digest::sha256, exchange::mlx_headers::FILE_LIMIT};
use ruat_mlx_content::source::preview_snapshot;

const T: &str = "[Content_Types].xml";
const R: &str = "_rels/.rels";
const D: &str = "matlab/document.xml";
const O: &str = "matlab/output.xml";
const ROLES: [&str; 8] = [
    T,
    R,
    D,
    O,
    "metadata/coreProperties.xml",
    "metadata/mwcoreProperties.xml",
    "metadata/mwcorePropertiesExtension.xml",
    "metadata/mwcorePropertiesReleaseInfo.xml",
];
fn types() -> Vec<u8> {
    let mut s = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/vnd.mathworks.matlab.code.document+xml"/>"#,
    );
    for (r, t) in ROLES[3..].iter().zip([
        "text/xml",
        "application/vnd.openxmlformats-package.core-properties+xml",
        "application/vnd.mathworks.package.coreProperties+xml",
        "application/vnd.mathworks.package.corePropertiesExtension+xml",
        "application/vnd.mathworks.package.corePropertiesReleaseInfo+xml",
    ]) {
        s.push_str(&format!(r#"<Override PartName="/{r}" ContentType="{t}"/>"#));
    }
    s.push_str("</Types>");
    s.into_bytes()
}
fn relations() -> Vec<u8> {
    let mut s = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#,
    );
    for (i, (r, t)) in [D, O, ROLES[5], ROLES[6], ROLES[7], ROLES[4]]
        .iter()
        .zip([
            "http://schemas.mathworks.com/matlab/code/2013/relationships/document",
            "http://schemas.mathworks.com/matlab/code/2013/relationships/output",
            "http://schemas.mathworks.com/package/2012/relationships/coreProperties",
            "http://schemas.mathworks.com/package/2014/relationships/corePropertiesExtension",
            "http://schemas.mathworks.com/package/2019/relationships/corePropertiesReleaseInfo",
            "http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties",
        ])
        .enumerate()
    {
        s.push_str(&format!(
            r#"<Relationship Id="rId{}" Target="{r}" Type="{t}"/>"#,
            i + 1
        ));
    }
    s.push_str("</Relationships>");
    s.into_bytes()
}
fn doc(title: &str, code: &str) -> Vec<u8> {
    format!(concat!(r#"<?xml version="1.0" encoding="UTF-8"?>"#,"\n",r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:pPr><w:pStyle w:val="title"/></w:pPr><w:r><w:t>{}</w:t></w:r></w:p><w:p><w:pPr><w:pStyle w:val="code"/></w:pPr><w:r><w:t><![CDATA[{}]]></w:t></w:r></w:p></w:body></w:document>"#),title,code).into_bytes()
}
fn crc(data: &[u8]) -> u32 {
    let mut x = !0_u32;
    for &b in data {
        x ^= u32::from(b);
        for _ in 0..8 {
            x = if x & 1 != 0 {
                (x >> 1) ^ 0xedb8_8320
            } else {
                x >> 1
            };
        }
    }
    !x
}
fn a16(v: &mut Vec<u8>, xs: &[u16]) {
    for x in xs {
        v.extend(x.to_le_bytes());
    }
}
fn a32(v: &mut Vec<u8>, xs: &[u32]) {
    for x in xs {
        v.extend(x.to_le_bytes());
    }
}
fn zip(
    title: &str,
    code: &str,
    opaque1: usize,
    opaque2: usize,
    marked: bool,
    flip: bool,
) -> Vec<u8> {
    let data = [
        types(),
        relations(),
        doc(title, code),
        vec![48; opaque1],
        vec![49; opaque2],
        vec![50; 8],
        vec![51; 8],
        vec![52; 8],
    ];
    let (mut out, mut central) = (Vec::new(), Vec::new());
    for (i, (r, d)) in ROLES.iter().zip(data).enumerate() {
        let count = u16::try_from(d.len()).unwrap();
        let mut packed = vec![1];
        a16(&mut packed, &[count, !count]);
        packed.extend(&d);
        if i == 3 && flip {
            packed[0] = 255;
        }
        let offset = out.len() as u32;
        let n = r.len() as u16;
        let extra = if i == 2 && marked { 20 } else { 0 };
        a32(&mut out, &[0x0403_4b50]);
        a16(&mut out, &[if extra == 20 { 45 } else { 20 }, 0, 8, 0, 0]);
        a32(&mut out, &[crc(&d), packed.len() as u32, d.len() as u32]);
        a16(&mut out, &[n, extra]);
        out.extend(r.as_bytes());
        if extra == 20 {
            a16(&mut out, &[1, 16]);
            out.extend([0; 16]);
        }
        out.extend(&packed);
        a32(&mut central, &[0x0201_4b50]);
        a16(&mut central, &[0, 20, 0, 8, 0, 0]);
        a32(
            &mut central,
            &[crc(&d), packed.len() as u32, d.len() as u32],
        );
        a16(&mut central, &[n, 0, 0, 0, 1]);
        a32(&mut central, &[0, offset]);
        central.extend(r.as_bytes());
    }
    let start = out.len() as u32;
    let len = central.len() as u32;
    out.extend(central);
    a32(&mut out, &[0x0605_4b50]);
    a16(&mut out, &[0, 0, 8, 8]);
    a32(&mut out, &[len, start]);
    a16(&mut out, &[0]);
    out
}
fn pin(bytes: &[u8]) -> String {
    sha256(bytes).iter().map(|b| format!("{b:02x}")).collect()
}
#[test]
fn ordinary_source_pin_and_opaque_scope() {
    let raw = zip("sample title", "a=2;\nb=3;", 8, 8, false, false);
    let h = pin(&raw);
    let s = preview_snapshot(&raw, Some(&h)).unwrap();
    assert!(
        s.contains(r#""role":"title""#)
            && s.contains(r#""role":"code""#)
            && s.contains(r#""expected_sha256_verified":true"#)
            && s.contains(r#""opaque_contents_verified":false"#)
    );
    let x = preview_snapshot(&raw, None).unwrap();
    assert_eq!(
        x,
        s.replace(
            r#""expected_sha256_verified":true"#,
            r#""expected_sha256_verified":false"#
        )
    );
    let other = zip("sample title", "a=2;\nb=3;", 8, 8, false, true);
    assert_ne!(raw, other);
    assert!(preview_snapshot(&other, Some(&h)).is_err());
    assert!(
        preview_snapshot(&other, Some(&pin(&other)))
            .unwrap()
            .contains(r#""opaque_contents_verified":false"#)
    );
    assert!(preview_snapshot(&raw, Some("unexpected")).is_err());
}
#[test]
fn explicit_profile_and_markup_guards() {
    for (t, c, marked) in [
        ("<w:object/>", "x=1;", false),
        ("A &amp; B", "x=1;", false),
        ("A", "x=1;]]><![CDATA[", false),
        ("", "x=1;", false),
        ("A", "", false),
        ("A", "x=1;", true),
    ] {
        assert!(preview_snapshot(&zip(t, c, 8, 8, marked, false), None).is_err());
    }
    let code = "r".repeat(4096);
    let title = "t".repeat(1024);
    assert!(preview_snapshot(&zip(&title, &code, 8, 8, false, false), None).is_ok());
    assert!(preview_snapshot(&zip(&(title + "x"), &code, 8, 8, false, false), None).is_err());
}
#[test]
fn exact_raw_cap_and_one_byte_over() {
    let n = zip("A", "x=1;", 64000, 0, false, false).len();
    let rest = FILE_LIMIT as usize - n;
    assert!(rest < 65535);
    let exact = zip("A", "x=1;", 64000, rest, false, false);
    assert_eq!(exact.len(), FILE_LIMIT as usize);
    assert!(preview_snapshot(&exact, Some(&pin(&exact))).is_ok());
    let over = zip("A", "x=1;", 64000, rest + 1, false, false);
    assert_eq!(over.len(), FILE_LIMIT as usize + 1);
    assert!(preview_snapshot(&over, None).is_err());
}
