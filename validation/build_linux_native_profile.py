#!/usr/bin/env python3
"""Auditable Linux native CLI build only, default compact read-only plan.

Use python3 -I -B in an isolated environment, with the full independently
approved source roster. Never a package, numerical or release approval.
Trusted source and installed toolchain required; not a sandbox.
"""
import argparse
import hashlib
import json
import os
import platform
import re
import selectors
import shlex
import shutil
import signal
import stat
import subprocess
import sys
import time
import tomllib
from pathlib import Path

PROFILES = {"release": "s", "release-speed": "3"}
PINNED = {
    "cargo": "f5feea24962b670205ff7e8d9d465e4a2444f8e5b741beb063d3060d09c40f7f",
    "rustc": "4b5fa0c9e8728ad557ac46724cfeee63b8e5849dd3c3e93f9f21ff32967730df",
}
CARGO_MANIFEST = "c054b2a1fda30a44a9a69c7b958c475118f5af0e9d3bfcce4658db874b6c46ea"
CARGO_LOCK = "c8adabf8e58728626ca975b71a4388af56de999c19b7f68ab696cc80ab31c404"
HEX = re.compile(r"[0-9a-f]{64}\Z")
REL = re.compile(r"[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.-]+)*\Z")
MAX_LOG = 8 << 20

class Refusal(RuntimeError):
    pass

def need(ok, why):
    if not ok:
        raise Refusal(why)

def sha(data):
    return hashlib.sha256(data).hexdigest()

def plain(raw, directory=True):
    p = Path(raw)
    need(p.is_absolute() and str(p) == str(raw) and ".." not in p.parts,
         "noncanonical absolute path")
    for q in reversed(p.parents):
        need(stat.S_ISDIR(q.lstat().st_mode), "redirected or missing directory")
    need((stat.S_ISDIR if directory else stat.S_ISREG)(p.lstat().st_mode),
         "not a plain directory/file")
    return p

def digest(raw, limit=128 << 20):
    p = plain(raw, False)
    size = p.stat().st_size
    need(size <= limit, "file too large")
    h = hashlib.sha256(); count = 0
    with p.open("rb") as f:
        while data := f.read(65536):
            count += len(data)
            need(count <= limit, "file too large")
            h.update(data)
    need(count == size, "file changed while reading")
    return {"sha256": h.hexdigest(), "bytes": count}

def read_small(raw, limit):
    p = plain(raw, False)
    n = p.stat().st_size
    need(n <= limit, "input too large")
    with p.open("rb") as f:
        data = f.read(limit + 1)
    need(len(data) == n, "input changed while reading")
    return data

def reject_env(env):
    exact = {"RUSTFLAGS", "RUSTDOCFLAGS", "RUSTC", "RUSTDOC",
             "RUST_TARGET_PATH", "CC", "CXX", "LD", "AR", "CFLAGS",
             "CXXFLAGS", "LDFLAGS", "LIBRARY_PATH", "GCC_EXEC_PREFIX",
             "COMPILER_PATH", "PKG_CONFIG"}
    prefixes = ("CARGO_", "RUSTUP_", "RUSTC_", "RUSTDOC_", "LD_",
                "PKG_CONFIG_", "CC_", "CXX_", "AR_")
    bad = sorted(k for k in env if k in exact or k.startswith(prefixes))
    need(not bad, "unapproved ambient override names: " + ", ".join(bad))

def parse_roster(data, expected):
    need(HEX.fullmatch(expected) and sha(data) == expected
         and 0 < len(data) <= 1 << 20 and data.endswith(b"\n"),
         "external source roster digest/framing")
    rows = {}; folded = set(); previous = ""
    for line in data.decode("ascii").splitlines():
        h, sep, n = line.partition("  ")
        need(sep and HEX.fullmatch(h) and REL.fullmatch(n) and n > previous
             and all(x not in ("", ".", "..") for x in n.split("/"))
             and n.casefold() not in folded, "invalid/unordered/duplicate roster")
        rows[n] = h; folded.add(n.casefold()); previous = n
    need(0 < len(rows) <= 8192, "roster count")
    return rows

def source(root, roster, expected):
    root = plain(root)
    rows = parse_roster(read_small(roster, 1 << 20), expected)
    names = set(); dirs = set(); total = 0
    for base, subdirs, files in os.walk(root, followlinks=False):
        for n in subdirs:
            p = plain(Path(base) / n)
            dirs.add(p.relative_to(root).as_posix())
        for n in files:
            p = plain(Path(base) / n, False)
            rel = p.relative_to(root).as_posix()
            need(rel in rows, "unlisted member")
            d = digest(p, 8 << 20); total += d["bytes"]
            need(total <= 128 << 20 and d["sha256"] == rows[rel], "source mismatch")
            names.add(rel)
    expected_dirs = {p.as_posix() for n in rows for p in Path(n).parents if p != Path(".")}
    need(names == set(rows) and dirs == expected_dirs, "source inventory mismatch")
    return rows

def no_config(root):
    for p in [root, *root.parents]:
        need(not (p / ".cargo").is_symlink(), "redirected Cargo configuration")
        for name in ("config", "config.toml"):
            q = p / ".cargo" / name
            need(not q.exists() and not q.is_symlink(), "unapproved Cargo configuration")

def fresh_output(root, raw):
    p = Path(raw)
    need(p.is_absolute() and str(p) == raw and ".." not in p.parts, "noncanonical output")
    plain(p.parent)
    need(not p.exists() and not p.is_symlink() and p != root
         and p not in root.parents and root not in p.parents, "existing/overlapping output")
    return p

def tools(bindir):
    bindir = plain(bindir)
    need(sys.platform == "linux" and platform.machine() == "x86_64", "Linux x86_64 only")
    found = {}
    for name, h in PINNED.items():
        p = plain(bindir / name, False)
        d = digest(p)
        need(d["sha256"] == h and os.access(p, os.X_OK), "unapproved toolchain")
        found[name] = {"path": str(p), **d}
    path = str(bindir) + ":/usr/bin:/bin"
    need(shutil.which("rustc", path=path) == found["rustc"]["path"], "wrong rustc")
    # Record actual resolved system candidates; no claim every linker subprocess is captured.
    system = {}
    for name in ("cc", "ld", "as", "ar"):
        p = shutil.which(name, path=path)
        need(p and Path(p).parent in (Path("/usr/bin"), Path("/bin")), "tool shadow")
        q = Path(p).resolve(strict=True)
        system[name] = {"resolved": str(q), **digest(q)}
    return found, path, system

def strict_json(raw):
    def unique(pairs):
        d = {}
        for k, v in pairs:
            need(k not in d, "duplicate JSON key")
            d[k] = v
        return d
    def invalid(s):
        raise Refusal("nonfinite JSON: " + s)
    return json.loads(raw, object_pairs_hook=unique, parse_constant=invalid)

def expected_args(kind, opt):
    lib = kind == "lib"
    return ["--crate-name","ruat","--edition=2024","src/lib.rs" if lib else "src/main.rs",
            "--error-format=json","--json=diagnostic-rendered-ansi,artifacts,future-incompat,unused-externs-silent",
            "--crate-type",kind,"--emit=dep-info,metadata,link" if lib else "--emit=dep-info,link",
            "-C","opt-level="+opt,"-C","linker-plugin-lto" if lib else "lto",
            "-C","codegen-units=1","--forbid=unsafe_code","--check-cfg","cfg(docsrs,test)",
            "--check-cfg",'cfg(feature, values("mat5-mxdouble-experimental"))',
            "-C","metadata=<ID>"] + (["-C","extra-filename=<ID>"] if lib else []) + [
            "--out-dir","<OUT>","-C","strip=symbols"] + (
            [] if lib else ["--extern","ruat=<LIB>"]) + ["--force-warn=unused_crate_dependencies"]

def included(raw, outdir, directory=False):
    p = plain(raw, directory)
    need(outdir in p.parents, "outside selected profile")
    return p

def executable_identity(raw):
    """Identity of the live regular native ELF, including execute mode."""
    p=plain(raw,False);mode=stat.S_IMODE(p.stat().st_mode)
    need(bool(mode & 0o111) and os.access(p,os.X_OK), "native artifact not executable")
    with p.open("rb") as f:header=f.read(64)
    need(len(header)==64 and header[:6]==b"\x7fELF\x02\x01"
         and int.from_bytes(header[18:20],"little")==62
         and int.from_bytes(header[16:18],"little") in (2,3), "not Linux ELF64 x86_64")
    d=digest(p)
    need(mode==stat.S_IMODE(p.stat().st_mode) and os.access(p,os.X_OK), "execute mode changed")
    return {"path":str(p),**d,"mode":mode}

def same_executable(a,b):
    return {k:v for k,v in a.items() if k!="path"}=={k:v for k,v in b.items() if k!="path"}

def parse_compiler(stdout, stderr, root, target, profile, rustc):
    """Pinned Rust 1.100.1 exact default two-crate recipe from real C61."""
    outdir = plain(target / profile); opt = PROFILES[profile]
    compiled = {}; linked = None; compile_dirs = {}; lib_suffix = None
    for line in stderr.decode().splitlines():
        if "Running `" not in line:
            continue
        m = re.search(r"Running `(.*)`$", line)
        need(m is not None, "unexpected invocation")
        words = shlex.split(m[1])
        ids = [i for i, w in enumerate(words) if w in ("rustc", str(rustc))]
        need(len(ids) == 1 and all("=" in w for w in words[:ids[0]]), "wrong compiler")
        args = words[ids[0]+1:]; kind = args[args.index("--crate-type")+1]
        need(kind in ("lib", "bin") and kind not in compiled, "unexpected crate")
        norm = []; i = 0
        while i < len(args):
            a = args[i]
            if a == "--out-dir":
                d = included(args[i+1], outdir, True)
                parts = d.relative_to(outdir).parts
                need(kind not in compile_dirs and len(parts)==4 and parts[:2]==("build","ruat")
                     and re.fullmatch(r"[0-9a-f]{16}",parts[2]) and parts[3]=="out",
                     "unexpected actual compiler output directory")
                compile_dirs[kind]=d; norm += [a,"<OUT>"]; i += 2
            elif a == "--extern":
                v = args[i+1]
                need(kind == "bin" and v.startswith("ruat="), "unexpected extern")
                linked = included(v[5:], outdir)
                need(linked.suffix == ".rlib", "wrong extern type")
                norm += [a,"ruat=<LIB>"]; i += 2
            elif a == "-C" and args[i+1].startswith(("metadata=","extra-filename=")):
                k,v = args[i+1].split("=",1)
                need(re.fullmatch(r"-?[0-9a-f]{16}",v) is not None, "invalid crate id")
                if k=="extra-filename":
                    need(kind=="lib" and lib_suffix is None and v.startswith("-"), "wrong lib suffix")
                    lib_suffix=v
                norm += [a,k+"=<ID>"]; i += 2
            else:
                norm.append(a); i += 1
        need(norm == expected_args(kind,opt), "unexpected effective compiler flags")
        compiled[kind] = args
    need(set(compiled)==set(compile_dirs)=={"lib","bin"} and lib_suffix is not None
         and compile_dirs["lib"].parent.name==lib_suffix[1:], "compiler output/suffix binding")
    messages = [strict_json(x) for x in stdout.splitlines()]
    need(len(messages)==3 and all(type(v) is dict for v in messages) and messages[-1].get("reason")=="build-finished"
         and messages[-1].get("success") is True and set(messages[-1])=={"reason","success"},
         "wrong cargo completion")
    artifacts = {}
    for m in messages[:-1]:
        need(set(m)=={"reason","package_id","manifest_path","target","profile","features","filenames","executable","fresh"}
             and m["reason"]=="compiler-artifact" and type(m["target"]) is dict
             and set(m["target"])=={"kind","crate_types","name","src_path","edition","doc","doctest","test"}
             and m["target"]["kind"] in (["lib"],["bin"])
             and type(m["filenames"]) is list and all(type(f) is str for f in m["filenames"])
             and type(m["features"]) is list and type(m["profile"]) is dict, "wrong cargo artifact schema/type")
        kind = m["target"]["kind"][0]
        need(kind not in artifacts and m["target"]["name"]=="ruat"
             and m["target"]["crate_types"]==[kind] and m["target"]["edition"]=="2024"
             and m["target"]["doc"] is True and m["target"]["test"] is True
             and m["target"]["doctest"] is (kind=="lib")
             and m["target"]["src_path"]==str(root/("src/lib.rs" if kind=="lib" else "src/main.rs"))
             and m["manifest_path"]==str(root/"Cargo.toml")
             and m["package_id"]=="path+"+root.as_uri()+"#ruat@1.0.0"
             and m["features"]==[] and m["fresh"] is False, "artifact identity/freshness/feature")
        p=m["profile"];need(p=={"opt_level":opt,"debuginfo":0,"debug_assertions":False,"overflow_checks":False,"test":False}
            and type(p["debuginfo"]) is int and all(p[k] is False for k in ("debug_assertions","overflow_checks","test")),
            "wrong artifact effective profile")
        files=[included(x,outdir) for x in m["filenames"]]
        if kind=="lib":
            expected_rlib=compile_dirs["lib"]/("libruat"+lib_suffix+".rlib")
            expected_rmeta=compile_dirs["lib"]/("libruat"+lib_suffix+".rmeta")
            need(m["executable"] is None and len(files)==2 and set(files)=={expected_rlib,expected_rmeta}
                 and linked==expected_rlib, "lib output/extra-filename/extern mismatch")
        else:
            need(files==[outdir/"ruat"] and m["executable"]==str(outdir/"ruat"),"noncanonical executable")
        artifacts[kind]=[{"path":str(f),**digest(f)} for f in files]
    need(set(artifacts)=={"lib","bin"}, "missing artifacts")
    exe=outdir/"ruat";stage=compile_dirs["bin"]/"ruat"
    final_identity=executable_identity(exe);stage_identity=executable_identity(stage)
    need(same_executable(stage_identity,final_identity), "actual native staging/published artifact mismatch")
    return {"effective_rustc_argv":compiled,"cargo_artifacts":artifacts,"artifact":final_identity,
            "native_staging":stage_identity,"effective_opt_level":opt}

def capture(command,cwd,env,output,tag,timeout,limit=MAX_LOG):
    """Only our new process group; bounded logs/timeout; not a sandbox."""
    op=output/(tag+".stdout");ep=output/(tag+".stderr")
    with op.open("xb") as a,ep.open("xb") as b:
        child=subprocess.Popen(command,cwd=cwd,env=env,stdin=subprocess.DEVNULL,stdout=subprocess.PIPE,
                               stderr=subprocess.PIPE,start_new_session=True)
        end=time.monotonic()+timeout;counts={child.stdout:0,child.stderr:0};sinks={child.stdout:a,child.stderr:b}
        try:
            with selectors.DefaultSelector() as sel:
                for stream in counts:sel.register(stream,selectors.EVENT_READ)
                while sel.get_map():
                    left=end-time.monotonic();need(left>0,"owned subprocess timeout")
                    for key,_ in sel.select(min(left,.5)):
                        f=key.fileobj;data=os.read(f.fileno(),65536)
                        if not data:sel.unregister(f);continue
                        left=limit-counts[f];sinks[f].write(data[:left]);counts[f]+=len(data[:left])
                        need(len(data)<=left,"owned subprocess log limit")
            code=child.wait(timeout=max(.01,end-time.monotonic()))
        except BaseException:
            try:os.killpg(child.pid,signal.SIGKILL)
            except ProcessLookupError:pass
            (output/(tag+".exit")).write_text(str(child.wait())+"\n")
            raise
        finally:
            child.stdout.close();child.stderr.close()
            for f in (a,b):f.flush();os.fsync(f.fileno())
    (output/(tag+".exit")).write_text(str(code)+"\n")
    need(code==0,"owned command failed: "+tag)
    return op.read_bytes(),ep.read_bytes()

def publish(path,data):
    """New-only file commit in our private directory; not crash-durable."""
    t=path.with_name(path.name+".tmp")
    owned=False; linked=False
    try:
        with t.open("xb") as f:
            owned=True
            f.write((json.dumps(data,indent=2,sort_keys=True)+"\n").encode());f.flush();os.fsync(f.fileno())
        os.link(t,path);linked=True
        t.unlink()
    except BaseException:
        # Never remove an earlier file. A failure after our own link attempts
        # rollback; outer exit and no stray tmp are still mandatory.
        if linked:
            try:path.unlink()
            except OSError:pass
        if owned:
            try:t.unlink()
            except OSError:pass
        raise

def receipt_ready(output,actual_outer_exit,expected_receipt_sha):
    """Initial *live* external readiness, not a signature or release verdict.
    Caller must supply the real independently observed wrapper exit and a
    separately retained expected receipt pin, never values from the receipt.
    """
    out=plain(output)
    need(type(actual_outer_exit) is int and actual_outer_exit==0,
         "missing, wrong, or nonzero actual outer exit")
    need(not any(p.name.endswith(".tmp") for p in out.iterdir())
         and not (out/"failure.json").exists() and not (out/"failure.json").is_symlink(),
         "failure, stray temporary receipt, or incomplete commit")
    raw=read_small(out/"build-receipt.json",MAX_LOG)
    need(HEX.fullmatch(expected_receipt_sha) and sha(raw)==expected_receipt_sha,"wrong independent receipt pin")
    d=strict_json(raw)
    need(d.get("schema")=="ruat-linux-native-build-receipt/1" and d.get("profile") in PROFILES
         and d.get("executed") is True and type(d.get("actual_exit")) is int and d["actual_exit"]==0
         and d.get("build_only") is True and all(d.get(k) is False for k in
             ("release_approved","numerical_gate_passed","wasm_built","feature_built","package_built")),
         "unexpected build-only receipt contract")
    prof=plain(out/"target"/d["profile"]);exe=plain(prof/"ruat",False);staging=included(d["native_staging"]["path"],prof)
    a=executable_identity(exe);b=executable_identity(staging)
    need(d["artifact"]==a and d["native_staging"]==b and same_executable(a,b), "receipt artifact/mode changed")
    return d

def main():
    need(__debug__ and sys.flags.isolated,"run python3 -I -B; not -O")
    ap=argparse.ArgumentParser(description=__doc__,allow_abbrev=False)
    ap.add_argument("--profile",choices=tuple(PROFILES),default="release")
    for n in ("source-roster","expected-source-sha256","toolchain-bin","output-directory"):
        ap.add_argument("--"+n,required=True)
    ap.add_argument("--execute",action="store_true")
    a=ap.parse_args();reject_env(os.environ)
    root=plain(Path(os.path.abspath(__file__)).parents[1]);no_config(root)
    rows=source(root,a.source_roster,a.expected_source_sha256)
    need(rows.get("Cargo.toml")==CARGO_MANIFEST and rows.get("Cargo.lock")==CARGO_LOCK
         and "build.rs" not in rows and "validation/build_linux_native_profile.py" in rows,"unexpected root manifest")
    doc=tomllib.loads((root/"Cargo.toml").read_text())
    need(doc["profile"]=={"release":{"opt-level":"s","lto":True,"codegen-units":1,"strip":True},
        "release-speed":{"inherits":"release","opt-level":3}} and doc["dependencies"]=={}
        and doc["lints"]["rust"]["unsafe_code"]=="forbid","unexpected profile contract")
    tc,path,system=tools(a.toolchain_bin);out=fresh_output(root,a.output_directory);target=out/"target"
    command=[tc["cargo"]["path"],"build","--locked","--offline","--profile",a.profile,"--bin","ruat",
             "-vv","--message-format=json-render-diagnostics","--target-dir",str(target),"--jobs","1"]
    plan={"schema":"ruat-linux-native-build-plan/1","profile":a.profile,"expected_opt_level":PROFILES[a.profile],
        "scope":"native-default-feature-only","source_roster_sha256":a.expected_source_sha256,
        "source_member_count":len(rows),"source_root":str(root),"toolchain":tc,"host_tool_candidates":system,
        "command":command,"expected_artifact":str(target/a.profile/"ruat"),"executed":False,"release_approved":False}
    if not a.execute:
        print(json.dumps(plan,indent=2,sort_keys=True));return
    out.mkdir(mode=0o700,exist_ok=False)
    try:
        for n in ("home","cargo-home","tmp"):(out/n).mkdir(mode=0o700)
        env={"HOME":str(out/"home"),"CARGO_HOME":str(out/"cargo-home"),"TMPDIR":str(out/"tmp"),
             "PATH":path,"LANG":"C.UTF-8","LC_ALL":"C.UTF-8","CARGO_INCREMENTAL":"0"}
        publish(out/"plan.json",plan)
        v,_=capture([tc["rustc"]["path"],"-vV"],root,env,out,"rustc",20)
        cv,_=capture([tc["cargo"]["path"],"-Vv"],root,env,out,"cargo",20)
        need(b"commit-hash: 20ddd01716a87c0fcf06ae4752d85a4abc15bcdf" in v
             and b"host: x86_64-unknown-linux-gnu" in v and b"release: 1.100.1" in cv,"toolchain version")
        stdout,stderr=capture(command,root,env,out,"build",900)
        actual=parse_compiler(stdout,stderr,root,target,a.profile,Path(tc["rustc"]["path"]))
        need(source(root,a.source_roster,a.expected_source_sha256)==rows and tools(a.toolchain_bin)==(tc,path,system)
            and actual["artifact"]==executable_identity(actual["artifact"]["path"])
            and actual["native_staging"]==executable_identity(actual["native_staging"]["path"]),"post-build identity")
        no_config(root)
        receipt={**plan,**actual,"schema":"ruat-linux-native-build-receipt/1","executed":True,"actual_exit":0,
                 "build_only":True,"release_approved":False,"numerical_gate_passed":False,
                 "wasm_built":False,"feature_built":False,"package_built":False,"environment":env,
                 "logs":{f.name:digest(f,MAX_LOG) for f in sorted(out.iterdir()) if f.suffix in (".stdout",".stderr",".exit")}}
        # A printed record alone is never acceptance. Flush before the final
        # new-only commit, then the caller must observe actual outer exit0.
        print(json.dumps(receipt,indent=2,sort_keys=True),flush=True)
        publish(out/"build-receipt.json",receipt)
    except BaseException as ex:
        if not (out/"build-receipt.json").exists():
            publish(out/"failure.json",{"schema":"ruat-linux-native-build-failure/1","profile":a.profile,
                "build_receipt_published":False,"reason":str(ex)[:4096]})
        raise

if __name__=="__main__":
    try:main()
    except (Refusal,OSError,ValueError,KeyError,IndexError,TypeError) as e:
        print("native profile refused:",e,file=sys.stderr);sys.exit(2)
