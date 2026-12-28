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
exchange, resume, REPL, and offline historical-workspace routes still need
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
MATLAB 脚本不兼容，明确拒绝。项目/交换/恢复/REPL/离线历史工作区暂仍依赖旧载体。
当前桥接仍受原有 typed runtime 工作与内存、输出上限约束；后续统一资源账本的
千万级实际能力尚未自动接入此脚本入口，不宣称无上限、MATLAB 替代或性能优势。

## Current acceptance evidence

Actual Linux release binary independently verified 53/53 black-box command/workbench invocations plus three backing-cap boundaries (0/7 reject scalar, 8 bytes accepts). See [reproducible independent runner](../validation/new-calc/README.md). The 53+3 frozen expected cases passed both development and optimized builds with identical actual records, including selected/all bindings, native COO→CSC→SpMV, structured errors, and explicit no fallback. Current merged default source 811 passed / 0 failed / 2 ignored, strict Clippy and format. The implementation also passed 49/49 retained mathematical acceptance checks, no-default refusal 2/2, fresh actual WASM and offline download tests (network0). Windows desktop schema source updated but GUI not physically tested; cross-platform CI is a separate gate. The initial typed calc profile was bounded and did not use the scalable ledger. The explicit native Dense mode below now uses that ledger; ordinary profile remains bounded. Arbitrary .m, complete language/loops/functions and toolbox coverage are not claimed.

**中文验收记录：** 当前 Linux 优化可执行程序独立 CLI/工作台 53/53 与实际资源边界3/3，全量默认811/0/2，严格格式及 Clippy，独立数学49/49、无默认功能拒绝2/2、实际 WASM 离线验证（网络0）。开发与优化记录完全一致。Windows GUI 源协议已迁移，尚未实体实测；跨平台 CI 单独确认。此前主入口为有限类型化子集；下文新增显式原生 Dense 模式接入可扩展账本，普通模式仍受限。不声称完整 MATLAB 语法或无上限规模。

## Native dense calculation (explicit resource context)

The default build also admits one genuinely resource-backed finite binary64
dense carrier through the same syntax parser, checked register IR and VM.
No legacy backing conversion occurs. The scale_f64 operator delegates the
shared native ordinary finite F64 kernel. Source aliases share the same
native owner.

    ruat calc script.rscript --native-input input.nvdense --resident-bytes 1600032 --work-credits 800016 --payload-bytes 800016 --result Y

The versioned independent carrier is exactly 8 ASCII bytes NVDENSE1, two
little-endian u64 positive extents (rows, columns), then exactly rows×columns
finite little-endian binary64 words in column-major order. It binds name A.
Example source: Alias=A;Y=scale_f64(Alias,-2);. This native profile supports
only names, aliases, and scale calls with literal finite F64 scalar arguments
(including nesting); A cannot be rebound. Calculations can explicitly rebind
other names. Existing ordinary dense and sparse source profiles remain bounded.
No automatic fallback or claim of hardware adaptive admission.

All three numeric budget flags are required; the selected result is optional
(all bindings including A are returned if omitted). Resident is logical
native owner capacity, work is 3N input + 4N per scale + N per emitted dense
binding, payload is 8N actual numeric ingress. Header and EOF sentinel are
fixed format metadata. The engine preflights conservative distinct owner
capacity before reading numerical data; actual allocation capacity is charged.
The explicitly quoted resource-context metadata is separate from numeric
resident bytes, as is bounded JSON response allocation. This is not total
process RSS or an OS resource guarantee. File reading is chunk-prepaid and
direct into one native allocation; incomplete/extra/nonfinite input and
nonfinite arithmetic reject without delivering partial results. The file is
checked for regular type and exact length; concurrent hostile replacement is
not a supported snapshot/authentication guarantee.

JSON uses the existing schema 3 and plan native-dense-v1, with actual
scale_calls, accepted_allocations, resident_peak_bytes, work_spent,
payload_spent, response_bound_bytes, and metadata_bytes receipt. A finite
2 MiB presentation cap is checked before numerical input; it is not an array
engine size cap. For larger numerical results, streaming file output is a
distinct future capability, not an implicit truncation. The presently
supported user entry point is therefore limited by selected JSON
presentation, not the old 100,000-element native backing limit.

### 中文：原生稠密计算

默认构建使用同一套词法、语法、验证 IR 与 VM，允许 --native-input
载入严格的 NVDENSE1 文件：8 字节标记、两个小端 u64 行列数、按列
主序存放有限 binary64。本功能仅支持 A 输入、别名和原生标量乘法
scale_f64(A,-2)；别名不复制底层数据。三项资源预算必须显式指定，
不伪造硬件自动探测，不回退旧解释器。2 MiB JSON 展示上限独立于计算
内核容量；更大型结果的流式存储尚待实现。
