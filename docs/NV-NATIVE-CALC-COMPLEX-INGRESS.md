# Native complex128 atomic import and roundtrip (N7e1)

The primary native typed calculation route now reads the same canonical
NVCOMPL1 carrier it writes. Input creates exactly two genuine tracked
finite F64 plane owners via the existing atomic group transaction.
The existing complex128 value, owner analysis, typed execution,
projection and shared bounded export transaction are reused; there is
no alternate interpreter, conversion to legacy Numeric, or array-sized
staging buffer.

## Quickstart: read, project and roundtrip

Create a genuine column-major native complex file:

```python
from pathlib import Path
import struct

shape = (2, 3)
r = [1, 2, 3, 4, 5, 6]
i = [-1, 0, 1, -0.0, 2, 3]
Path('C.nv').write_bytes(b'NVCOMPL1' + bytes([len(shape)]) + bytes(7)
    + struct.pack('<'+'Q'*len(shape), *shape)
    + struct.pack('<'+'d'*len(r), *r)
    + struct.pack('<'+'d'*len(i), *i))
Path('roundtrip.rscript').write_text('D=C;')
Path('project.rscript').write_text('X=real(C);Y=imag(C);')
```

```sh
cargo build --release --locked --offline --bin ruat
target/release/ruat calc roundtrip.rscript --native-input C=C.nv \
  --result D --output copy.nv --native-output-format nvcompl1 \
  --disk-bytes 1048576
cmp C.nv copy.nv
target/release/ruat calc project.rscript --native-input C=C.nv --result X
```

The alias-only roundtrip makes no fake constructor calls or numerical
kernel calls. Output bytes are identical to the input. Real/imag
projection uses the actual corresponding input owner, not a new copy.
Use ordinary real operations on the projections or explicitly recompose
with `complex(Y,X)` to swap the two planes. The scope is the fresh native
ordinary typed engine, not a persistent complex REPL or arbitrary
complex mathematics.

## Carrier and atomicity

The existing NVCOMPL1 header is 8 magic bytes, rank u8 and seven zero
reserved bytes, then rank little-endian u64 extents. N actual
column-major binary64 real words follow, then N imaginary words.
Header H=16+8rank; exact byte extent H+16N. Rank zero means one value,
and any supported zero extent produces two genuine zero-capacity owners.
Header shape, checked multiply/extent, file size and selected output
compatibility are checked before payload input.

The existing shared group admission checks the complete two-owner
resident, work, payload and slot floors under the same ledger lock.
Only actual paid 256-word chunks are read through the existing finite
binary64 decoder. Real and imaginary sections use one bounded 2048B
decoder buffer per phase. Each final plane is prepared in the group;
only after both finite checks and the final EOF sentinel does one
atomic commit publish both. Failure or cancellation destroys the actual
raw/prepared holders before the reservation is released. No published
half-pair exists. Successful direct pair commit is irrevocable; later
primary cancellation can discard the entire pair, not half.

The error index is global over the planar payload, so imaginary index
j becomes N+j and absolute byte offset H+8(N+j). Raw nonfinite
word bits are reported exactly; a short read or cancellation preserves
the already paid chunk prefix. Earlier real input diagnostics remain
unchanged. Persistent session startup and :load reject complex input
before payload, preserving prior real state and budget.

## Shared ownership, resource admission and exact fees

One unique complex input file creates two genuine owners with numeric
resident capacity 16N (each installed actual capacity reported).
An exact repeated input path shares both original plane owners;
different files are distinct regardless of identical contents.
A compound zero-physical-slot logical bundle expands to its two actual
physical classes in initial and later accounting, even if unused.
Root projections authenticate the actual ordered source plane and
never accept a wrong owner merely because its bytes match.
Metadata records and root proof are explicitly accounted; numerical
allocation is not attributed to metadata-only composition/projection.

| Action for one unique complex carrier | Actual work credits | Actual payload |
|---|---:|---:|
| Import | 6N | 16N bytes |
| Selected complex inline (total incl. import) | 8N | 16N bytes |
| Selected real projection inline (total incl. import) | 7N | 16N bytes |
| Selected complex binary roundtrip (total incl. import/output) | 12N + H/8 | 32N + H bytes |

Binary output disk reservation is H+16N. A same-path alias doesn't
pay for input again. A selected real projection uses the existing
real output tariff. Caller actual resident, work, payload, slots,
metadata and response budgets still govern admission; there is no
artificial numerical-size cap. The 2 MiB default inline response cap
is independent of the scalable bounded file path.

## Independent actual release evidence

112 actual calculation CLI cases passed (66 computed, 46 explicitly
refused), plus two session startup/load refusal cases. Independent
actual file reread verified eight large outputs, containing 1,212,054
binary64 words (9,696,432 numerical bytes) against exact raw patterns,
including signed zeros, subnormal and maximum finite values. Each
shape has an exact input/output alias roundtrip, real and imaginary
files and independently expected swapped-plane output. Both genuine
input numerical allocations are reused throughout the alias and
projection routes; no extra numerical owner is created.

| Shape | Roundtrip complex bytes | Logical numeric peak | Work credits roundtrip | Total payload |
|---|---:|---:|---:|---:|
| 100,003 × 1 | 1,600,080 | 1,600,048 | 1,200,040 | 3,200,128 |
| 2 × 3 × 17,001 | 1,632,136 | 1,632,096 | 1,224,077 | 3,264,232 |

The genuine roundtrip files have the same exact SHA-256 as the
original inputs:
`ea854511bafa973badb5f94a6976058198a4e9bbe5d590667ced4c6bbe3a7741`
and
`0d342c026044ea0322ddf3617d2fef94166e37edda3d7765e979899d0120f014`.
Actual alias-only counters are zero, projection counters reflect one
real and one imaginary operation, and swapped recomposition follows
one real constructor plus two each real/imag projections. All eight
use two allocations, and the two separate equal-byte files vs exact
same input path retain four vs two physical owners. Actual nine
nonfinite windows verify the exact global index, raw bits and
absolute file offset. For example N257, imag index256 yields global
513, offset4136, and no result. Session scope refusals leave actual
work, payload, allocations, resident, owner/pin/reservation usage zero
and ledger Ready.

Initial optimized cloud Linux alias roundtrip elapsed about 0.0101 s
for each shape, including process and file I/O. These are actual
workload observations, not a same-device MATLAB comparison or
process RSS.

The formerly unknown complex input fixture is an intentional
diagnostic migration: its unchanged C64 B input is now recognized,
but complex(A,B) still rejects a complex operand at compile before
payload, kernels zero. Original input/source and rejection evidence
are retained. This is not a broad relaxation of scope.

- [Independent V fixtures and session test](../validation/native-complex-ingress-v/README.md)
- [Independent R preregistration](../validation/native-complex-ingress-r/PREREG.md)

## 简体中文

原生主计算引擎现可真正读写相同的 NVCOMPL1 复数文件。沿用两真实F64
平面所有者与现有组事务，将两个平面完整有限值校验和最终EOF通过后，
一次原子提交两个所有者；错误或取消不会发布半个复数值。
原生输入的精确路径别名共享两实际所有者，不以内容相同为由合并来源。
实虚部投影复用真正的输入所有者，同一脚本可执行已有的普通实数运算。
直接别名往返不调用虚构的构造或求解内核，真实输入输出字节一致。
资源预算真实计费：导入6N工作/16N载荷、复数往返12N+H/8工作，
仍保留全部显式的资源及文件校验。仅支持新鲜普通主Typed VM，
不假装已有完整复数算术、持久复数会话或FFT。

112/112实际计算CLI、2/2会话拒绝通过；真实10万级两种形状，
八份完整实际输出1,212,054个浮点字逐位核验，往返原始文件及
实虚部输出完全匹配。数值所有者为真实两次输入分配，别名、投影及
重组不增加数值分配。初次云端优化往返约0.0101秒（含进程和I/O），
不构成MATLAB同机性能对拍。旧合法复数载体现在识别成功，但错误的
complex(A,B)复数操作数仍在编译前置拒绝；旧结果没有被悄悄放宽。


## Full gates · 2027-01-03

- **2,090 default / 2,126 expanded tests passed, zero failures**, each
  explicitly retaining 88 ignored tests. 12 earlier large native
  scale fixtures are separately executed.
- New 15 private + 3 public R tests each Debug, optimized, and direct
  optimized one-MiB stack. Previous 45 focused cases pass all modes.
  Actual group admission, malformed data, allocation/prepare,
  second-plane reads, before/after commit, root witness forgery,
  output cancellation and post-return Ready/zero-ledger checks passed.
- 112/112 calc plus 2/2 session. 559 unaffected prior raw case groups
  byte-exact; one intentional typed refusal migration, same old
  source and input bytes. Three strict Clippy passes, 49 acceptance
  checks, schema7/8/9 actual streams, 173 historic combinations,
  three 400k actual observations, 45 WASM cases and four byte-identical
  offline artifact rebuilds pass.
- Canonical release executable 9,560,776 B within existing 9,568,256 B
  artifact budget, SHA-256
  `56703f0c3a2561fb55c3dc20a5af7a07fc49db2f597acdef4a10eb9936dd9476`.
  This is an artifact budget, not a numerical-size limit.
- Previous N7e0 Linux/Windows standard and expanded remote jobs
  8/8+30/30 pass. This checkpoint remote CI remains pending at publication.

[Actual results and raw hashes](../validation/native-complex-ingress-v/actual/README.md)
| [Actual resource harness logs](../validation/native-complex-ingress-r/actual/).
