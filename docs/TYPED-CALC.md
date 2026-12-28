# Primary typed calculation (development source)

English | [中文](#中文说明)

The development executable routes `ruat calc` and the standalone native
Workbench script-run protocol to the same typed, verified runtime. This
replaces the independent legacy Workspace batch evaluator at those two
entrypoints. There is no automatic fallback or old-result emulation.
The downloadable RC is unchanged until a new release is actually published.

```sh
cargo build --locked --offline --release --bin ruat
./target/release/ruat calc examples/typed-calc.rscript
./target/release/ruat calc examples/typed-calc.rscript --result Y
./target/release/ruat calc examples/typed-calc.rscript --result Y --resident-bytes 1048576
```

The default build enables the typed runtime; `--no-default-features`
intentionally disables typed calculation, not redirects it to the old parser.
Ordinary finite F64 (not certified rounding) is the primary numerical profile.

## Dense source

Supports named assignments, finite scalar/matrix literals, value aliases,
one-based indexing including `A(:)`, `A(:,j)`, `A(i,j)` and linear indexing,
explicit `cow_set_f64(A,i,j,value)`, and `gemm_f64(A,B)`. Aliases remain
immutable when COW writes a new value. GEMM and COW can execute in one script.
This is a subset of a native language; general operators/function syntax,
strings, arbitrary MATLAB .m scripts, general control flow, arbitrary rank,
and toolboxes are not accepted by this primary source profile. The existing
branch, repeat, mixed-host and numerical-factor APIs are not implicitly invoked.

## Native sparse source

One real carrier supplies input COO T and dense vector X. Existing native
carrier validation, duplicate accumulation, zero dropping, canonical CSC
construction and ordinary SpMV run once through the same verified VM. For
example:

```text
S=sparse_coo_f64(T);
Alias=S;
Y=spmv(Alias,X);
```

```sh
python -I -B validation/runtime-sparse-fixtures/generate.py sparse-fixtures
./target/release/ruat calc sparse-fixtures/sparse-plan.rscript --input sparse-fixtures/B-1.nvcoo --result Y
```

Omit `--result` to emit all bindings (including T, X and CSC aliases).
The bounded NVCOO carrier format is described in [native sparse replay](NV-A02-SPARSE.md).
The new primary path reads only the one named carrier; it does not synthesize a
second replay or densify a sparse matrix. Currently its native allocation/work
admission still uses the conservative existing sparse-runtime quote.

## Output and limits

One complete UTF-8 JSON record is written to stdout. Schema **3**,
`scope:"typed-calc-v1"`, `status:"computed"`, `profile:"ordinary-f64-v1"`,
`layout:"column-major"` and `plan:"dense-v1"` or `"sparse-v1"`.
The `variables` map contains named values (or the single requested `--result`).
Each contains `kind`, `dtype:"f64"`, `shape` and
`encoding:"ieee754-binary64-hex-word"`. Dense `bits` are column-major
16-hex-digit IEEE words. CSC `ptr` and `row` are zero-based indexes with
`bits` stored in canonical CSC order. COO `triples` are
`[one_based_row,one_based_column,"hexword"]` in original input order.
The receipt reports actual kernel/GEMM/COW/view/legacy CSR-adapter counts,
conservative numeric quote and bounded response quote. A computed record does
not imply independent numerical verification.

Errors are schema 3 records, `status:"error"`, stable code/stage/source-byte
span, actual started-kernel count, case and input offset (where applicable).
Exit code 0 means computed, 2 means failure; no partial variables record is
emitted on a compiler, runtime, or admission error. An OS write failure
cannot guarantee atomic delivery to a broken output stream.

Source size remains 128 KiB and the current typed lexer admits ASCII.
The bridge uses the incumbent bounded runtime, at most 8 MiB of admitted
numeric/index backing, 200M logical work credits, and a distinct conservative
2 MiB JSON response bound (Workbench further bounds to 4096 components and
256 KiB). `--resident-bytes` only lowers that existing numeric backing
capability. These limits are not process RSS, timing guarantees, or the
hardware-driven scalable ledger migration. The newer separately verified
resource-context/numeric-owner scale work is not automatically used by
this primary source bridge.

## Intentional incompatibilities

The old `calc SCRIPT NEW_OUTPUT_DIR [INPUT.csv]` positional invocation and its
CSV/.ruws export are not accepted by the new calculation command. Old syntax
is reported as an error, never retried through Workspace. Existing project,
exchange, resume, and offline historical-workspace routes still need
the legacy Workspace carrier and will be migrated separately. Source save
rather than evaluation remains available in Workbench. The specialized
`runtime-experimental` commands remain typed-path engineering/verification
harnesses, not a second fallback calculator.

## 中文说明

开发版默认的 `ruat calc SCRIPT [--result NAME] [--resident-bytes N]
[--input FILE.nvcoo]` 与原生工作台独立脚本运行统一进入同一类型化编译器与虚拟机，
不再回退至旧 Workspace。默认普通有限 F64，支持矩阵字面量、别名、一基索引、
显式写时复制 `cow_set_f64`、普通矩阵乘法 `gemm_f64`。指定一个 NVCOO 文件时，
原生 COO→规范 CSC→SpMV 只实际执行一次，不构造稠密矩阵或重复回放。

输出 schema 3，`variables` 保存所有变量或指定结果，使用列主序 F64 的逐位十六进制
编码；CSC 的 ptr/row 使用零基索引。错误返回结构化错误码、源码字节范围、实际内核
启动次数，失败无部分变量。旧批处理输出目录/CSV 位置参数、旧脚本运算符与任意
MATLAB 脚本不兼容，明确拒绝。项目/交换/恢复/离线历史工作区暂仍依赖旧载体。
当前桥接仍受原有 typed runtime 工作与内存、输出上限约束；后续统一资源账本的
千万级实际能力尚未自动接入此脚本入口，不宣称无上限、MATLAB 替代或性能优势。

## Current acceptance evidence

Actual Linux release binary independently verified 53/53 black-box command/workbench invocations plus three backing-cap boundaries (0/7 reject scalar, 8 bytes accepts). See [reproducible independent runner](../validation/new-calc/README.md). The 53+3 frozen expected cases passed both development and optimized builds with identical actual records, including selected/all bindings, native COO→CSC→SpMV, structured errors, and explicit no fallback. Current merged default source 811 passed / 0 failed / 2 ignored, strict Clippy and format. The implementation also passed 49/49 retained mathematical acceptance checks, no-default refusal 2/2, fresh actual WASM and offline download tests (network0). Windows desktop schema source updated but GUI not physically tested; cross-platform CI is a separate gate. The initial typed calc profile was bounded and did not use the scalable ledger. The explicit native Dense mode below now uses that ledger; ordinary profile remains bounded. Arbitrary .m, complete language/loops/functions and toolbox coverage are not claimed.

**中文验收记录：** 当前 Linux 优化可执行程序独立 CLI/工作台 53/53 与实际资源边界3/3，全量默认811/0/2，严格格式及 Clippy，独立数学49/49、无默认功能拒绝2/2、实际 WASM 离线验证（网络0）。开发与优化记录完全一致。Windows GUI 源协议已迁移，尚未实体实测；跨平台 CI 单独确认。此前主入口为有限类型化子集；下文新增显式原生 Dense 模式接入可扩展账本，普通模式仍受限。不声称完整 MATLAB 语法或无上限规模。

## Native dense calculation (explicit resource context)

The default build admits genuinely resource-backed finite binary64 dense
carriers through the same syntax parser, checked register IR and VM. No
legacy backing conversion occurs. `scale_f64` and `gemm_f64` delegate the
shared native ordinary F64 kernels; the GEMM arithmetic body is also used by
the existing ordinary typed VM. Source aliases share the same native owner.

    ruat calc script.rscript --native-input input.nvdense --resident-bytes 1600032 --work-credits 800016 --payload-bytes 800016 --result Y
    ruat calc script.rscript --native-input A=left.nvdense --native-input B=right.nvdense --resident-bytes N --work-credits W --payload-bytes P --result C

The versioned carrier is exactly 8 ASCII bytes NVDENSE1, two little-endian
u64 positive extents (rows, columns), then exactly rows×columns finite
little-endian binary64 words in column-major order. An unnamed path binds A;
repeat `--native-input NAME=PATH` for additional names. Names are existing
ASCII identifiers (up to 48 characters), sorted lexically; duplicate names
are refused. Exact identical supplied path spellings share a single imported
owner, not merely equal contents or a guessed physical file identity.
All unique headers precede shared compilation and signature verification;
no native numeric bodies are read before the verified resource quote.

Example source: `C=gemm_f64(A,B); Y=scale_f64(C,-2);`. The native profile
supports names, aliases, scale calls with literal finite F64 scalar arguments
and ordinary two-input GEMM calls, including nested calls. Input names cannot
be rebound; other names can. GEMM requires matching inner extents, uses
ascending-inner separate binary64 multiplication/addition, no FMA or
reassociation, and canonical positive zero output. No automatic fallback or
claim of hardware adaptive admission. Numeric extent limits come from checked
addressability and actual resource budgets, not the historical 100k cap.

All three numeric budget flags are required; the selected result is optional
(all bindings including input aliases are returned if omitted). Nominal
resident preflight is 8 × (unique input words + each producing scale/GEMM
register's output words); registers remain live in the current VM. For a
GEMM of m×k and k×n, exact work is `mk+kn+2mn+2mkn` (two finite input scans,
output initialization and final scan, and separate multiply/add). Input work
is 3N per unique import, scale 4N per output, JSON N per emitted binding.
Known exact GEMM work prepayment is capped at its complete tariff: there is
no paid unused tail on success, while failure retains actual paid credits.
Payload is 8N per unique numeric ingress. Header and EOF sentinel are fixed
format metadata. The actual reserve rechecks resource policy, and actual
allocation capacity, not just requested length, is charged. The explicitly
quoted context metadata is separate from numeric resident bytes and bounded
JSON response allocation. The retained compiler metadata limits are source
128 KiB, inputs/names128, registers4096, binds512; this is not total process
RSS or an OS resource guarantee. File reading is chunk-prepaid and
direct into one native allocation; incomplete/extra/nonfinite input and
nonfinite arithmetic reject without delivering partial results. The file is
checked for regular type and exact length; concurrent hostile replacement is
not a supported snapshot/authentication guarantee.

JSON uses the existing schema 3 and plan native-dense-v1, with actual
scale_calls, gemm_calls, input_owners, accepted_allocations, resident_peak_bytes, work_spent,
payload_spent, response_bound_bytes, and metadata_bytes receipt. A finite
2 MiB presentation cap is checked before numerical input; it is not an array
engine size cap. For larger numerical results, the streamed selected result file route below
is explicit, not an implicit truncation. The JSON presentation limit is not
the old 100,000-element native backing limit.

### 中文：原生稠密计算

默认构建使用同一套词法、语法、验证 IR 与 VM，允许 --native-input
载入严格的 NVDENSE1 文件：8 字节标记、两个小端 u64 行列数、按列
主序存放有限 binary64。支持重复 --native-input NAME=PATH、别名、原生标量乘法
scale_f64(A,-2) 与矩阵乘法 gemm_f64(A,B)。同一完全相同的路径拼写
只载入一个真实所有者；输入名不可重绑定。计算保持列主序与逐项普通
F64 运算，不使用融合乘加或隐式回退。三项资源预算必须显式指定，
不伪造硬件自动探测，不回退旧解释器。2 MiB JSON 展示上限独立于计算
内核容量；更大型结果可使用下文明确的文件输出方式。

## Native selected result file output (streamed)

For larger results, the same default native calculation accepts a selected
result and a new output path. Input and output use the same canonical NVDENSE1
carrier, enabling an actual file round trip without a JSON array or an extra
full numeric buffer. All four finite budget flags are required:

    ruat calc script.rscript --native-input in.nvdense --result Y --output out.nvdense --resident-bytes 16000000 --work-credits 10000003 --payload-bytes 16000024 --disk-bytes 8000024

With multiple inputs and GEMM, resident and numeric work follow the exact
verified-plan formulas above. For N selected output words, add 3N+3 export
work (logical word read/encode/write-digest and 3 fixed header credits).
Payload adds exact complete output 24+8N bytes to unique numeric ingress.
Disk lease is 24+8N logical output bytes; it is actually reserved
through creation, writing, final publication and temporary cleanup. The lease
is released at completion, while the committed external result remains on
disk. This is not a long-lived filesystem quota, total process RSS, free-space
guarantee, or wall-clock estimate. Metadata capacity is separately quoted.

The writer reads the actual immutable native owner with a live job pin,
prepaying work and payload for bounded chunks of at most 256 words / 2048
bytes. SHA-256 is incremental over the written canonical header and words.
A small schema 3 descriptor with encoding nvdense1-le-f64, exact byte length,
whole-file SHA and actual receipts is prepared before publication. No output
path, full JSON bits or numeric staging Vec is returned. The former 2 MiB
JSON-array cap still applies when --output is not supplied.

The destination must be absent (including a dangling symlink or directory).
A create_new temporary in the same directory is written, synchronized and
checked for exact length, then the complete file becomes visible via an
atomic no-replace hard-link operation. The filesystem must support this
operation; there is no rename-overwrite or copy fallback. Cancellation before
the successful link leaves no final result, and no cancellation failure is
reported after that irrevocable commit. Ordinary precommit failure removes
the temporary; an OS refusal to remove it is explicitly reported. If cleanup
fails after final publication, the result remains complete and the receipt
reports temporary_cleanup_pending instead of denying a committed result.
No adversarial concurrent path replacement, power-loss/crash durability, or
broken-stdout delivery guarantee is claimed.

### 中文：原生大型结果文件输出

同一个默认 calc 入口增加 --output 和 --disk-bytes，要求明确指定
--result 与四项有限预算。结果按真实原生数值所有者分块写为独立
NVDENSE1 文件，计算不经过 JSON 大数组，不复制完整结果。文件字节
及 SHA-256 可独立检查并供下一次 calc 直接读入。以文件系统支持的
不覆盖原子硬链接公布完整文件；路径存在即拒绝，失败不公布部分
结果，提交后不再因取消否认已完成文件。不声称任意磁盘容量、断电
持久化或全部 MATLAB 功能。


## Stateful primary typed REPL

The default ruat repl uses the same primary dense typed parser, verified
register IR, numeric VM and ordinary F64 Dense/view model as ruat calc.
It no longer invokes the legacy Workspace interpreter. Each nonblank
stdin line (LF or CRLF) is one atomic typed program; use semicolon-delimited
assignments on one line. Successful requests return the last assigned
binding as one compact schema 3 JSON record on stdout, plan dense-repl-v1;
there is no prompt or banner. The source SHA is the exact framed request
bytes without the line delimiter. An EOF-terminated final line is evaluated.

    ruat repl --resident-bytes 8388608 --response-bytes 2097152

Example input:

    A=[1 2;3 4];
    B=A;
    A=cow_set_f64(A,1,1,9);
    Y=gemm_f64(A,B);
    :get B
    :vars
    :clear
    :quit

:get NAME returns one existing binding; :vars returns all current bindings;
:clear returns an empty binding record and releases session references;
:quit stops without another record. Blank lines are ignored. These control
records use zero numeric work/kernel receipt (presentation is not numeric
execution). Unsupported commands and failed compiler, execution, capacity,
cancellation or response requests produce structured errors and do not
replace any existing session binding. Subsequent requests can continue.
Natural EOF or quit is process status 0; invalid startup usage or I/O
delivery failure is status 2.

The session maintains real immutable typed values: staged commits clone the
binding map and Arc references, not numerical backing, and only publish
after complete selected response generation. Aliases/contiguous views of
the same actual Dense owner are charged once for physical retained resident
capacity; explicit COW creates a distinct backing when needed. The existing
logical payload estimate remains conservative. Startup resident and JSON
response limits may be lowered; source lines are bounded at 128 KiB. This
scope is the current bounded primary dense profile, not persistent native
file-backed job/ledger sessions, general language/control flow, whole
workspace persistence or total process RSS. Native input/streaming and
named native GEMM remain available in calc; recovery/resume storage is a
separate migration, not a compatibility fallback.

### 中文：有状态的原生交互

默认 repl 使用与 calc 相同的类型化解析器、IR、VM 和普通 F64
不可变数据。每行原子执行，可在同一行分号分隔多条赋值，成功输出
最后赋值的变量；:get NAME 查单个变量，:vars 查看全部，:clear
清空，:quit 退出。失败、取消、资源或显示限制不会发布暂存结果，
旧变量与别名继续可用；不会重跑历史脚本或回退旧 Workspace。
当前为有限稠密交互范围，原生文件输入/流式结果和通用持久化工作区
仍分别通过 calc 或后续迁移，不声称完整 MATLAB 语言。
