#!/usr/bin/env python3
"""Independent release-notice/profile QA; no extraction, build, network or execution."""
import argparse
import base64
import hashlib
import html.parser
import io
import json
import os
from pathlib import Path, PurePosixPath
import re
import stat
import tarfile
import zipfile

PROFILE = "RUAT-DISTRIBUTION-LICENSES 1"
LEGACY = "legacy-pinned"
MARKER = "License profile: " + PROFILE
BUNDLE_PATH = "licenses/RUAT-DISTRIBUTION-LICENSES-v1.txt"
ROOT_SHA = "2d74d85f7125831be255473b5c6e19e14ac823c6649a90e2286283be36b427e3"
UPSTREAM_SHA = "3823dda7cf046602f4b4e77ec8e227863dc4736037cc85bb33d9f19febe16bb7"
SUN_SHA = "3ba10cd82fbae064287ee39dc35eac5bbfe75eec6fa2d0b9ce946bc224b793f1"
NOTICE_SHA = "c004fa15d8d6b878b9705c4c55ba3d5ab97239925cdc005e06fd0794c924652b"
MAX_MEMBER = 8 * 1024 * 1024
MAX_WINDOWS_ARCHIVE = 26 * 1024 * 1024
WIN_ORDER = ("RUAT.Workbench.exe", "ruat.exe", "LICENSE.txt", "README.txt", "SHA256SUMS.txt")
SUN = re.compile(rb"/\* origin: FreeBSD /usr/src/lib/msun/src/s_expm1\.c \*/\n/\*\n.*?\n \*/\n", re.S)
CSP = ("default-src 'none'; script-src 'unsafe-inline' 'wasm-unsafe-eval'; "
       "style-src 'unsafe-inline'; img-src data:; connect-src 'none'")
NOTICE_DETAILS_CSS = '#ruat-licenses{margin:14px 0 0;padding:10px 14px;border:1px solid var(--line);background:white;color:var(--ink)}#ruat-licenses summary{cursor:pointer;font-weight:600}'
NOTICE_TEXT_CSS = '#ruat-license-text{width:auto;max-width:100%;max-height:none;text-align:left;border-right:0;color:var(--ink);white-space:pre-wrap;overflow-wrap:anywhere;overflow:visible;user-select:text;padding:10px 0}'
NOTICE_PREFIX = '</footer><details id="ruat-licenses"><summary>Software licenses / 软件许可</summary><pre id="ruat-license-text">'
NOTICE_SUFFIX = '</pre></details></main>'


def require(condition, why):
    if not condition:
        raise ValueError(why)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def plain(path, directory=False):
    st = path.lstat()
    redirect = stat.S_ISLNK(st.st_mode) or getattr(st, "st_file_attributes", 0) & 0x400
    require(not redirect and (stat.S_ISDIR(st.st_mode) if directory else stat.S_ISREG(st.st_mode)),
            "redirected or non-plain release input")
    return st


def fixed_input(root, relative):
    # Only the four fixed names below, not an archive-controlled path or search.
    require(relative in ("LICENSE", BUNDLE_PATH,
                        "licenses/libm-0.2.15-LICENSE.txt", "src/physics/unified/historical_exp.rs"),
            "unexpected license input name")
    root = Path(os.path.abspath(root))
    file = root / relative
    for d in reversed(file.parents):
        plain(d, directory=True)
    return read_plain(file, MAX_MEMBER)


def read_plain(file, limit):
    st = plain(file)
    require(0 < st.st_size <= limit, "release input size")
    with file.open("rb") as f:
        data = f.read(limit + 1)
    require(len(data) == st.st_size, "release input changed")
    return data


def verify_source(root):
    mit = fixed_input(root, "LICENSE")
    upstream = fixed_input(root, "licenses/libm-0.2.15-LICENSE.txt")
    derivative = fixed_input(root, "src/physics/unified/historical_exp.rs")
    notice = fixed_input(root, BUNDLE_PATH)
    sun = SUN.findall(derivative)
    require(sha(mit) == ROOT_SHA and sha(upstream) == UPSTREAM_SHA
            and len(sun) == 1 and sha(sun[0]) == SUN_SHA and sha(notice) == NOTICE_SHA,
            "release license differs from independently reviewed source profile")
    # The complete source permissions are present verbatim, not merely an identifying heading.
    require(all(v in notice for v in (mit, upstream, sun[0])), "incomplete release notice")
    return notice


class NoticePage(html.parser.HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.target_count = 0
        self.in_notice = False
        self.notice_parts = []
        self.csp = []
        self.in_script = False
        self.scripts = []
        self.in_style = False
        self.styles = []

    def handle_starttag(self, tag, attrs):
        d = dict(attrs)
        require(not self.in_notice, "HTML markup inside static license text")
        if tag == "pre" and d.get("id") == "ruat-license-text":
            self.target_count += 1
            self.in_notice = True
        if tag == "meta" and d.get("http-equiv", "").lower() == "content-security-policy":
            self.csp.append(d.get("content"))
        if tag == "script":
            self.in_script = True
        if tag == "style":
            self.in_style = True

    def handle_endtag(self, tag):
        if self.in_notice:
            require(tag == "pre", "unexpected closing tag inside static license text")
            self.in_notice = False
        if tag == "script":
            self.in_script = False
        if tag == "style":
            self.in_style = False

    def handle_data(self, data):
        if self.in_notice:
            self.notice_parts.append(data)
        if self.in_script:
            self.scripts.append(data)
        if self.in_style:
            self.styles.append(data)


def verify_html(path, expected_notice, expected_wasm=None):
    # Artifact QA only; this does not execute a page or claim browser security in general.
    return verify_html_bytes(read_plain(Path(path), MAX_WINDOWS_ARCHIVE), expected_notice, expected_wasm)


def verify_html_bytes(raw, expected_notice, expected_wasm=None):
    p = NoticePage()
    text = raw.decode("utf-8")
    p.feed(text)
    p.close()
    require(p.csp == [CSP], "offline CSP changed")
    # The editor line-number pre and review-mode footer are intentionally hidden/narrow.
    # Require the exact reviewed separate notice panel plus scoped overrides; not a browser test.
    styles = "".join(p.styles)
    require(styles.count(NOTICE_DETAILS_CSS) == 1 and styles.count(NOTICE_TEXT_CSS) == 1
            and text.count(NOTICE_PREFIX) == 1 and text.count(NOTICE_SUFFIX) == 1
            and text.index(NOTICE_PREFIX) < text.index(NOTICE_SUFFIX),
            "offline static license panel/layout differs from reviewed profile")
    require(p.target_count == 1 and not p.in_notice
            and "".join(p.notice_parts).encode("utf-8") == expected_notice,
            "single-file HTML missing the exact static distribution notice")
    payloads = re.findall(r"atob\('([A-Za-z0-9+/=]+)'\)", "".join(p.scripts))
    require(len(payloads) == 1, "expected one embedded WASM payload")
    module = base64.b64decode(payloads[0], validate=True)
    require(module.startswith(b"\0asm"), "invalid embedded WASM header")
    if expected_wasm is not None:
        require(module == read_plain(Path(expected_wasm), MAX_WINDOWS_ARCHIVE),
                "embedded WASM differs from actual build module")
    return {"notice_sha256": sha(expected_notice), "html_sha256": sha(raw),
            "wasm_sha256": sha(module), "wasm_independent_file_compared": expected_wasm is not None}


def verify_windows(path, approved_sha, profile, notice):
    require(profile in (PROFILE, LEGACY), "explicit package license profile required")
    require(re.fullmatch(r"[0-9a-fA-F]{64}", approved_sha or ""), "independent approved ZIP hash required")
    data = read_plain(Path(path), MAX_WINDOWS_ARCHIVE)
    require(sha(data) == approved_sha.lower(), "ZIP differs from independent approved hash")
    with zipfile.ZipFile(io.BytesIO(data)) as z:
        entries = z.infolist()
        require(tuple(e.filename for e in entries) == WIN_ORDER, "noncanonical ZIP inventory")
        for e in entries:
            require(0 < e.file_size <= MAX_MEMBER, "ZIP member size")
        files = {e.filename: z.read(e) for e in entries}
    expected = "".join(f"{sha(files[n]).upper()}  {n}\n" for n in WIN_ORDER[:-1]).encode()
    require(files["SHA256SUMS.txt"] == expected, "ZIP manifest mismatch")
    readme = files["README.txt"].decode("utf-8")
    if profile == PROFILE:
        require(files["LICENSE.txt"] == notice and MARKER in readme, "missing independent distribution notice")
    else:
        require(sha(files["LICENSE.txt"]) == ROOT_SHA and MARKER not in readme, "not a legacy pinned package")
    return {"profile": profile, "zip_sha256": sha(data), "license_sha256": sha(files["LICENSE.txt"])}


def verify_linux(path, approved_sha, notice):
    require(re.fullmatch(r"[0-9a-fA-F]{64}", approved_sha or ""), "independent approved Linux archive hash required")
    path = Path(path)
    plain(path)
    # The independent expected artifact identity is checked before parsing on the same handle.
    # No archive member is extracted; only bounded license/manifest paths are read.
    with path.open("rb") as stream:
        digest = hashlib.sha256()
        for block in iter(lambda: stream.read(65536), b""):
            digest.update(block)
        require(digest.hexdigest() == approved_sha.lower(), "Linux archive differs from independent approved hash")
        stream.seek(0)
        with tarfile.open(fileobj=stream, mode="r:gz") as z:
            members = {}
            for m in z:
                require(len(members) < 8192 and m.name not in members and m.name
                        and not m.name.startswith("/") and "\\" not in m.name
                        and all(v not in ("", ".", "..") for v in m.name.split("/"))
                        and not PurePosixPath(m.name).is_absolute()
                        and (m.isfile() or m.isdir()), "unexpected Linux archive member")
                members[m.name] = m
            def small(name):
                m = members.get(name)
                require(m is not None and m.isfile() and 0 < m.size <= MAX_MEMBER, "missing/large Linux notice member")
                return z.extractfile(m).read()
            required = {"ruat", "ruat-workbench-observation", "RUAT.html", "LICENSE",
                        BUNDLE_PATH, "NOTICE.txt", "SHA256SUMS"}
            require(all(k in members and members[k].isfile() for k in required), "incomplete Linux package")
            regular_names = {k for k, v in members.items() if v.isfile()} - {"SHA256SUMS"}
            mit = small("LICENSE")
            actual = small(BUNDLE_PATH)
            pointer = small("NOTICE.txt")
            page = small("RUAT.html")
            sums = small("SHA256SUMS").decode("utf-8")
    rows = {}
    for row in sums.splitlines():
        parts = row.split("  ", 1)
        require(len(parts) == 2 and re.fullmatch("[0-9a-f]{64}", parts[0])
                and parts[1] not in rows, "Linux digest manifest")
        rows[parts[1]] = parts[0]
    require(set(rows) == regular_names and sha(mit) == ROOT_SHA and actual == notice
            and BUNDLE_PATH.encode() in pointer and rows.get("LICENSE") == ROOT_SHA
            and rows.get(BUNDLE_PATH) == NOTICE_SHA and rows.get("NOTICE.txt") == sha(pointer)
            and rows.get("RUAT.html") == sha(page), "missing independent Linux distribution notice")
    html_result = verify_html_bytes(page, notice)
    # Full Linux relocation pilot verifies all archive payload hashes and runtime separately.
    return {"profile": PROFILE, "archive_sha256": approved_sha.lower(), "notice_sha256": sha(actual),
            "html": html_result, "scope": "notice and independent archive identity; full relocation gate separate"}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("source", type=Path)
    p.add_argument("--html", type=Path)
    p.add_argument("--wasm", type=Path)
    p.add_argument("--windows-zip", type=Path)
    p.add_argument("--windows-profile", choices=(PROFILE, LEGACY))
    p.add_argument("--windows-sha256")
    p.add_argument("--linux-tar", type=Path)
    p.add_argument("--linux-sha256")
    args = p.parse_args()
    notice = verify_source(args.source)
    result = {"profile": PROFILE, "notice_sha256": sha(notice), "source": "known notice bytes"}
    if args.html:
        require(args.wasm is not None, "supply actual built WASM for HTML artifact check")
        result["html"] = verify_html(args.html, notice, args.wasm)
    else:
        require(args.wasm is None, "--wasm needs --html")
    if args.windows_zip:
        result["windows"] = verify_windows(args.windows_zip, args.windows_sha256, args.windows_profile, notice)
    else:
        require(args.windows_profile is None and args.windows_sha256 is None, "ZIP parameters without archive")
    if args.linux_tar:
        result["linux"] = verify_linux(args.linux_tar, args.linux_sha256, notice)
    else:
        require(args.linux_sha256 is None, "tar hash without archive")
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
