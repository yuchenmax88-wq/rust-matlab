"""Independent Python struct/zlib carrier oracle; entirely synthetic, not MATLAB."""
import hashlib
import json
from pathlib import Path
import struct
import subprocess
import sys
import zlib

if len(sys.argv) != 3:
    raise SystemExit("usage: synthetic_export.py ADAPTER NEW_EVIDENCE_DIRECTORY")
binary = Path(sys.argv[1]).resolve(strict=True)
out = Path(sys.argv[2]).resolve()
out.mkdir(exist_ok=False)

def run(*args):
    result = subprocess.run([str(binary), *map(str, args)], capture_output=True, check=True)
    assert not result.stderr, result.stderr
    reply = json.loads(result.stdout)
    assert reply["status"] == "ok", reply
    return reply

def bits(value):
    return struct.unpack("<Q", struct.pack("<d", value))[0]

def column_plane(values, rows, cols):
    return [bits(values[r * cols + c]) for c in range(cols) for r in range(rows)]

# Deliberately non-symmetric shapes, split complex and signed-zero/subnormal/max.
expected = {
    "A": (2, 3, [1., -0., 5e-324, 1.7976931348623157e308, -2., 2.2250738585072014e-308], None),
    "Long_name": (2, 2, [1., 2., -0., -4.], [-0., 0., 5e-324, -3.]),
    "Z": (1, 1, [9.], None),
}
source = out / "input.ruws"
source.write_text("ruat-workspace 2\n" + "".join(
    ("complex" if im is not None else "var") + f"\t{name}\t{r}\t{c}\t" +
    ",".join(map(repr, re)) + ("\t" + ",".join(map(repr, im)) if im is not None else "") + "\n"
    for name, (r,c,re,im) in expected.items()) + "history\tno_execution()\n", encoding="utf-8")
mat = out / "export.mat"
reply = run("export", source, mat, "Long_name", "A")
raw = mat.read_bytes()
assert reply["selected"] == ["A","Long_name"] and reply["excluded"] == ["Z"]
assert reply["history_entries_omitted"] == 1 and reply["source_execution"] is False
assert reply["mat_sha256"] == hashlib.sha256(raw).hexdigest()
assert reply["writer_prepaid_work"] + reply["verification_prepaid_work"] == reply["total_prepaid_work"] <= 48 * 1024 * 1024

def element(buf, p):
    assert p + 8 <= len(buf)
    word, count = struct.unpack_from("<II", buf, p)
    small = word >> 16
    if small:
        assert 0 < small <= 4
        data = buf[p+4:p+4+small]
        assert not any(buf[p+4+small:p+8])
        return word & 0xffff, data, p+8
    end = p + 8 + count
    aligned = (end + 7) & ~7
    assert aligned <= len(buf) and not any(buf[end:aligned])
    return word, buf[p+8:end], aligned

def matrix(buf):
    typ, data, end = element(buf, 0)
    assert typ == 14 and end == len(buf)
    fields = []
    p = 0
    while p < len(data):
        typ, value, p = element(data, p)
        fields.append((typ,value))
    assert [t for t,_ in fields[:4]] == [6,5,1,9]
    flags, nz = struct.unpack("<II", fields[0][1])
    assert flags in (6, 0x806) and nz == 0
    r,c = struct.unpack("<ii", fields[1][1])
    name = fields[2][1].decode("ascii")
    complex_ = flags == 0x806
    assert len(fields) == (5 if complex_ else 4)
    if complex_:
        assert fields[4][0] == 9
    re = list(struct.unpack("<" + "Q"*(r*c), fields[3][1]))
    im = list(struct.unpack("<" + "Q"*(r*c), fields[4][1])) if complex_ else None
    return name, (r,c,re,im)

def independent_read(data):
    assert data.startswith(b"MATLAB 5.0 MAT-file") and data[124:128] == b"\x00\x01IM"
    p = 128
    clear = bytearray(data[:128])
    values = {}
    while p < len(data):
        typ,n = struct.unpack_from("<II",data,p)
        assert typ == 15 and p+8+n <= len(data)
        wire = data[p+8:p+8+n]
        reader = zlib.decompressobj()
        unpacked = reader.decompress(wire) + reader.flush()
        assert reader.eof and not reader.unused_data and not reader.unconsumed_tail
        name,value = matrix(unpacked)
        assert name not in values
        values[name] = value
        clear.extend(unpacked)
        p += 8+n # No guessed top-level alignment.
    assert p == len(data)
    return values, bytes(clear)

wire_values, clear_bytes = independent_read(raw)
want = {n:(r,c,column_plane(re,r,c),None if im is None else column_plane(im,r,c))
        for n,(r,c,re,im) in expected.items() if n in ("A","Long_name")}
assert wire_values == want
assert reply["clear_sha256"] == hashlib.sha256(clear_bytes).hexdigest()
assert run("inspect", mat)["source_sha256"] == reply["mat_sha256"]
duplicate = out / "export_again.mat"
run("export", source, duplicate, "A","Long_name")
assert duplicate.read_bytes() == raw

# A different writer: Python constructs every inner level5 field itself and
# uses its standard zlib encoder, not the Rust canonical bytes.
def tag(kind, data):
    return struct.pack("<II", kind, len(data)) + data + b"\0" * ((-len(data)) % 8)

def make_matrix(name, sample):
    r,c,re,im = sample
    data = tag(6,struct.pack("<II",6 if im is None else 0x806,0))
    data += tag(5,struct.pack("<ii",r,c))
    data += tag(1,name.encode("ascii"))
    data += tag(9,struct.pack("<"+"Q"*(r*c),*column_plane(re,r,c)))
    if im is not None:
        data += tag(9,struct.pack("<"+"Q"*(r*c),*column_plane(im,r,c)))
    return tag(14,data)

independent = b"MATLAB 5.0 MAT-file, independent Python synthetic".ljust(116,b" ") + b"\0"*8 + b"\x00\x01IM"
for name in ("A","Long_name"):
    packed = zlib.compress(make_matrix(name, expected[name]), level=6)
    independent += struct.pack("<II",15,len(packed)) + packed
assert independent_read(independent)[0] == want
other = out / "python.mat"
other.write_bytes(independent)
def parse_snapshot(path):
    result = {}
    lines = path.read_text().splitlines()
    assert lines[0] == "ruat-workspace 2"
    for line in lines[1:]:
        fields = line.split("\t")
        kind,name,r,c,re,*im = fields
        assert kind in ("var","complex") and name not in result
        result[name] = (int(r),int(c),[bits(float(v)) for v in re.split(",")],
                        [bits(float(v)) for v in im[0].split(",")] if im else None)
    return result
row_expected = {n:(r,c,list(map(bits,re)),None if im is None else list(map(bits,im)))
                for n,(r,c,re,im) in expected.items() if n in ("A","Long_name")}
for carrier, label in [(mat,"native"),(other,"python")]:
    native = out / f"{label}.ruws"
    run("import", carrier, native)
    assert parse_snapshot(native) == row_expected
report = {"scope":"synthetic Python struct/zlib independent oracle, not MATLAB",
          "export_members":len(wire_values),"export_sha256":reply["mat_sha256"],
          "clear_sha256":reply["clear_sha256"],"roundtrip_bits":"exact",
          "deterministic":True,"independent_python_writer_import":"exact",
          "total_prepaid_work":reply["total_prepaid_work"]}
(out/"RESULT.json").write_text(json.dumps(report, indent=2)+"\n")
print(json.dumps(report))
