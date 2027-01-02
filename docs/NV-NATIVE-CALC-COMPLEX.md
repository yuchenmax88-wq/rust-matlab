# Unified native ordinary complex values (N7e0)

> For the current atomic dual-plane NVCOMPL1 input and genuine roundtrip, see [N7e1](NV-NATIVE-CALC-COMPLEX-INGRESS.md). This historical checkpoint records output-only scope at N7e0 publication.

The primary native typed calculation engine now has genuine complex128
values, not a separate interpreter or the old limited FFT pathway. The
existing C64 logical dtype is represented by two finite immutable
tracked binary64 plane owners. Constructing a complex value or selecting
a plane does not allocate or copy numerical storage; the same primary
resource ledger, type verification, ownership analysis and stream
transaction apply to both real and complex values.

## Quickstart

The real input carrier stores canonical column-major binary64. Create
two real arrays with the same logical shape and use the existing primary
calculation CLI:

```python
from pathlib import Path
import struct

def real_file(path, axes, values):
    assert len(values) == __import__('math').prod(axes)
    Path(path).write_bytes(b'NVARRAY1' + bytes([len(axes)]) + bytes(7)
        + struct.pack('<'+'Q'*len(axes), *axes)
        + struct.pack('<'+'d'*len(values), *values))

real_file('R.nv', (2, 3), [1, 2, 3, 4, 5, 6])
real_file('I.nv', (2, 3), [-1, 0, 1, -0.0, 2, 3])
Path('complex.rscript').write_text(
    'C=complex(A,B); D=C; X=real(D); Y=imag(C);')
```

```sh
cargo build --release --locked --offline --bin ruat
target/release/ruat calc complex.rscript --native-input A=R.nv \
  --native-input B=I.nv --result C
```

The selected JSON variable has dtype `complex128`, logical shape and
two arrays of IEEE754 hexadecimal words, `real_bits` followed by
`imag_bits`. Signed zero, subnormal and maximum finite bits remain intact.
Choose X or Y to select the original real plane as an ordinary canonical
F64 value. Ordinary real arithmetic on these projections continues to use
the existing typed engine.

For a scalable binary output, explicitly select the new complex file
format:

```sh
target/release/ruat calc complex.rscript --native-input A=R.nv \
  --native-input B=I.nv --result C --output C.nv \
  --native-output-format nvcompl1 --disk-bytes 1048576
```

This file is created atomically and does not overwrite an existing
destination. Select X/Y with the prior real carriers if you need only
one real plane. A wrong dtype/format combination is refused before
payload import. **Complex carrier input is not yet implemented in
N7e0**; the next checkpoint must add a genuine atomic dual-plane import.
The existing real input carriers remain valid. This is not a claim of
complex FFT, MATLAB script compatibility, general complex arithmetic, or
full complex file roundtrip.

## Semantics and resource ownership

| Capability | Actual contract |
|---|---|
| Shape | Existing native rank 0–8, including supported zero axes; equal full canonical real shapes and true backing extent |
| Dtype | Existing private C64 (public complex128); two ordered binary64 planes |
| Composition | Validate current genuine job pins, share both handles; logical payload 16N bytes, one or two unique numerical owners |
| Projection | Same chosen owner with original logical shape; no numeric copy/materialization; real typed kernels available thereafter |
| Alias | Exact same owner/path deduplicates; equal raw bytes alone do not merge owners |
| Scope | Fresh ordinary primary typed path, real and complex aliases; unsupported complex arithmetic/views, structured/persistent or mixed factor/CSC lanes explicitly refused |
| Output | Inline paid reads 2N; binary work 6N + header words and exact payload/disk bytes; one genuine bounded stream transaction |

The numerical value is separate from its metadata. Construct and
projection may create small accounted metadata wrappers, but do not
create additional numerical buffers or consume numerical work credits.
The static pair-class proof expands the genuine component classes,
deduplicating physical owner IDs. A same-context committed tracked
owner may be pinned by the currently active job, while a foreign
context cannot authenticate. A same-owner real/imag pair retains one
physical owner yet exports two complete logical planes with full
actual logical read/write charges. No hardcoded 1024-point or small
matrix limit is imposed by this representation.

### Binary carrier NVCOMPL1

All quantities are little-endian:

- Magic 8 bytes `NVCOMPL1`.
- Rank u8 and seven reserved zero bytes, followed by rank u64 extents.
- N binary64 real words in canonical column-major order, then N binary64
  imaginary words in the same order.
- Exact byte extent `16 + 8*rank + 16*N`; no appended or hidden planes.

The binary output uses the existing same-directory temporary file,
disk reservation, sync, hard-link commit and cancellation cleanup,
with one bounded packing buffer and actual plane pins. It reports
the actual output SHA-256. There is no array-sized staging buffer and
no silent fallback or truncation.

## Independent initial actual release evidence

95 actual CLI cases passed (58 computed, 37 explicit refusals).
A separate independent re-read of every large file verified all 808,036
binary64 words across six actual outputs, including full complex and
both projection files for each shape. Both real projections were byte
identical to their respective real input carriers, including headers.

| Shape | Complex file bytes | Logical numeric ledger peak | Numeric allocations | Actual work credits (complex stream) |
|---|---:|---:|---:|---:|
| 100,003 × 1 | 1,600,080 | 1,600,048 | 2 | 1,200,040 |
| 2 × 3 × 17,001 | 1,632,136 | 1,632,096 | 2 | 1,224,077 |

The second case contains 102,006 complex elements. Exact raw
complex output SHA-256 values:
`ea854511bafa973badb5f94a6976058198a4e9bbe5d590667ced4c6bbe3a7741`
and
`0d342c026044ea0322ddf3617d2fef94166e37edda3d7765e979899d0120f014`.
All positive/negative zero, minimum subnormal and maximum finite
patterns were rechecked directly. Optimized cloud Linux initial
elapsed time for complete complex stream was about 0.011/0.012 s,
including process/input/output. This is a workload-specific observed
time, not a same-device MATLAB speed comparison or process RSS.

The equal-byte distinct vs exact same-path control produced the same
128-byte logical complex file while using two vs one actual numerical
owner respectively, 96 vs 48 bytes of numeric resident peak and
work 76 vs 58. The selected inline response cap test computed a
55,157-element complex value (actual bound 2,097,119 bytes) and rejected
55,158 at the same 2 MiB caller response cap before execution. The file
stream avoids that inline output bound while retaining resource budgets.

- [Independent V fixtures](../validation/native-complex-calc-v/README.md)
- [Frozen R preregistration](../validation/native-complex-calc-r/PREREG.md)

## 简体中文

主Typed VM现已具备真正的原生普通复数值（complex128）。沿用已有
F64物理所有者和统一资源账本，以顺序固定的两个不可变平面保存实部、
虚部；`complex(A,B)`、`real(C)`、`imag(C)` 不创建或复制数值缓冲区，
仅使用真实的已计价元数据。相同路径或同一所有者真实去重，
内容恰好相同但不同来源的所有者不合并。投影保留原rank-N逻辑形状，
可接入已有普通实数运算。输入需为同形状、全量规范连续的真实F64，
无隐式广播、转换或物化。

新 `NVCOMPL1` 输出格式为 rank/维度头、完整实部平面和完整虚部平面，
使用既有有界流式输出和原子提交，第二平面取消失败不会留下半成品。
本轮尚不接受直接复数文件输入，下轮补双平面原子导入，再接可扩展FFT。
不宣称复数算术、任意长度FFT或MATLAB全面兼容已经完成。

95/95实际CLI通过（58计算、37明确拒绝），真实100003×1与
2×3×17001两个形状的完整复数及实虚部共六份文件、808,036个
binary64原始字逐位独立核验；两组实虚部输出与原输入逐字节一致。
两个规模均为真实两次F64输入分配，构造及投影没有新增数值分配；
逻辑数值峰值1,600,048/1,632,096B，复数文件约1.60/1.63MB。
初次云Linux优化完整复数输出约0.011/0.012秒（含进程/IO），
不是同机MATLAB性能对拍。资源准入按用户的实际预算，而不是任意计算规模上限。


## Full gates · 2027-01-02

- **2,072 default / 2,108 expanded tests passed, zero failures**, retaining
  88 explicitly ignored tests in each full run. 12 earlier large native
  fixtures are run separately.
- Current independent R: 10 private + 2 public in Debug, optimized, and
  direct optimized one-MiB stack. Previous rectangular 33 focused tests
  also passed in all three modes. Actual complex second-plane cancel,
  prepublication and successful postpublication snapshots verified full
  resource release and a Ready ledger; no hidden numeric allocation.
- 95/95 new actual CLI and 465 earlier primary case groups byte-exact,
  49 acceptance checks, three strict Clippy passes, actual schema7/8/9
  raw stream checks, 173 prior historical combinations, three full
  400k observations and 45 actual WASM cases. Four offline artifacts
  reproduce exactly.
- Canonical native binary 9,542,432 B within existing 9,568,256 B artifact
  budget, SHA-256
  `b985ad5f0790aea50b5fea08986a1d8d90ef0731ae91008410964f21f8271719`.
  Artifact budget is not a numerical-size cap.
- Previous N7d4b remote Linux/Windows standard/expanded 8/8+30/30
  green; this checkpoint's remote CI remains pending at publication.

[Actual results and raw hashes](../validation/native-complex-calc-v/actual/README.md)
| [Actual resource harness logs](../validation/native-complex-calc-r/actual/).
