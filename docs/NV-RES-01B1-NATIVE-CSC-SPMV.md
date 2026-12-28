# NV-RES-01b.1 — Native U64/F64 canonical CSC and generic sparse matrix–vector multiplication

[中文说明](#中文说明) · [Scalable native F64](NV-RES-01B0A-NATIVE-F64.md) · [Resource architecture](NUMVERIS-ADAPTIVE-RESOURCE-ARCHITECTURE.md)

This milestone extends the same opt-in native Rust `runtime-scalable-value-experimental` feature and shared resource ledger. Concrete U64/F64 owners and native immutable canonical CSC support genuinely large sparse shapes and generic matrix–vector computation. No default numerical cap is silently changed; the older bounded symbolic LLᵀ and linear solve are not yet migrated. This is not MATLAB compatibility or a MATLAB performance comparison.

## 01b.1a — Native indices, typed ingress and canonical CSC

Native U64 owners use the same sealed actual Vec and immutable allocation/pinning transaction as byte and F64 owners. `allocate_u64_progression` is a generic checked unsigned affine progression, not a diagonal-only matrix generator. Wide preflight reports the first invalid index before native allocation; actual work W=3n. `import_u64` and `import_f64` admit concrete borrowed primitive slices from callers. External source ownership/capacity is outside the ledger; no fabricated source allocation or claim that the context accounts the caller's entire RSS. Destination capacity is actual native Vec storage. Work (U64 2n; finite F64 3n) and input payload 8n are jointly checked and paid under one lock before each chunk read/write; neither debit partially commits when the other refuses. F64 nonfinite source reports exact input index/raw bits, discards pending output, and retains the actual prepaid chunk allowances.

`validate_csc` takes three genuine immutable same-job native pins (U64 column pointers and row indices, F64 values), not arbitrary descriptive keys or raw buffers. The view is borrowed and validated, no heap composite, new pin or duplicate matrix copy. Shape rows/cols u64, logical product u128; checked pointer length cols+1, exact row/value count, finite nonzero values, nondecreasing canonical pointers, in-range strictly increasing rows within each column. No hidden fixed 100k axis or 300k nnz cap; actual addressability, finite caller ledger budgets and indexing still apply. Empty valid shapes, rectangular, arbitrary banded and irregular structure are supported under the same canonical rules. No dense expansion, sort, deduplication, zero dropping or symmetry assumption. Structural validation precisely meters pointer/value/row scans and per-column pointer end reads: W=2(cols+1)+cols+4nnz. A failed scan returns no validated view, preserves existing owners and exactly retains prepaid work. The actual native capacities are deduplicated by genuine immutable owner identity, not equal data or pointer guesses.

## 01b.1b — One real generic CSC SpMV

`spmv_csc` takes the genuine same-job validated borrowed CSC view and pinned F64 vector of length cols. It allocates exactly one actual F64 output of nrows, initializes +0 once, then visits every column in ascending order including empty columns and each canonical stored row in ascending global slot order. Per column it prepays x and pointer-end reads; per stored entry it prepays row/value reads, separate ordinary binary64 RN multiplication, finite product check, current output read, separate RN addition, finite sum check, and output write. Exact work W=rows+2cols+8nnz. No FMA, row reordering, diagonal shortcut, dense materialization, hidden scratch, repeat validation scan, or skipping zero products. First nonfinite Product/Add reports exact original row, column, global slot and raw result; cancellation/failure retains paid work, immutable inputs and previous owners, no partial output. Actual capacity top-up, project/job/observed budgets and atomic native commit are the same shared transaction.

## Actual native 1M and 10M CSC data / generic calculation

The independent canonical validation uses generic native progression to create actual pointers and row indices, and native F64 fill for A=2I. It checks all words against independently generated streaming SHA-256 LE references and exact component work.

| Actual square order / nnz | Native canonical storage, each stage actual | Exact generation+validation work | Process peak RSS | Full supervised child wall |
| ---: | ---: | ---: | ---: | ---: |
| 1,000,000 | 24,000,008 B | 14,000,005 | 25,664 KiB | 0.437 s |
| 10,000,000 | 240,000,008 B | 140,000,005 | 236,672 KiB | 1.857 s |

The independent actual SpMV calculation constructs the same genuine canonical CSC and a nonconstant native x: base 1.25, middle floor(n/3) values −2.5. Every actual output word and source invariant is checked against the frozen independent reference; y is exactly 2.5 or −5.0. For the 10M order case, this is 10M actual stored values and indices (not 10^14 dense elements).

| Actual square order | Actual peak logical numeric bytes | Exact complete pipeline work | SpMV own work | SpMV kernel elapsed | Child wall incl verification | Process peak RSS |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000,000 | 40,000,008 | 27,666,672 | 11,000,000 | 45.903 ms | 0.209 s | 41,516 KiB |
| 10,000,000 | 400,000,008 | 276,666,672 | 110,000,000 | 461.538 ms | 2.853 s | 392,984 KiB |

Both actual independent residuals are zero; exact energy numerators 49,999,975/499,999,975 over denominator4, final LE output SHA-256 `4a09608d063b8d2488869597c4c9a8c1f190e9af99690f7db07a98b06f247383` and `36a727a0223f6966b10d486b61aa25d93564072b916a6ffd81cc2bf7db64b6aa`. Original source ptr/row/value/x digests unchanged. Each run in a separate supervised Linux cloud child: canonical explicit numeric384MiB and child AS768MiB, SpMV explicit512MiB/work350M and child AS1GiB, real host MemAvailable checked, cgroup not visible/unknown. No assumption that logical peak equals RSS, no unbounded guarantee or physical admission extrapolation, and no comparative speed claim. The stored diagonal case demonstrates this actual scale; independent real **non-diagonal rectangular, irregular and banded CSC** cases passed via the same generic calculation path. Arbitrary giant fill and large sparse factorization/solve are different operations to migrate next.

A second supervised run of the final integrated optimized repository binary independently reproduced the same actual capacities, complete and kernel work, energies, output hashes and zero residuals. At 1M, process wall0.376s, RSS42,444KiB and SpMV58.473ms; at10M, process wall3.943s, RSS394,272KiB and SpMV615.449ms. These observed timing differences are not hidden. No MATLAB comparison.

## Validation and reproduction

Final Linux integrated resource-only feature 774/0/2 and combined features 815/0/8 passed strict Clippy and formatting; default ignored cases include the separately verified actual large scale tests. Optimized U64 public3/resource6, CSC public2/resource5, SpMV public4/resource7 all passed; both public references regenerate byte-exactly. Independent A public tests passed native U64 progression, arbitrary ingress, mixed typed ownership, exact range/atomic debit controls; B public 23 synthetic cases (7 valid, 16 exact refusals) and supervised canonical sizes passed; generic SpMV independent public 20 arithmetic cases (13 finite, 7 exact Product/Add refusals) plus resource/origin/length/shape and supervised sizes passed. Independent release-equivalent combined resource gate 67 passed/0 failed/2 incumbent ignored, including U646, CSC5, SpMV7 groups; actual capacity, paid source reads/writes, atomic payload/work, exact cancellation, source ownership/drop, genuine pressure/admission and concurrent work/memory controls. SpMV static preflight3480 and compute3664 ≤4096 logical role, owner role88≤256. Tests perform actual data operations, not synthetic allocation outcomes. All 16 incumbent optimized artifacts plus the separately tracked C2 and sparse 01c optimized executables (18 total) regenerated byte-identical. Old raw17/host/max and dispatcher markers, default quality, 49/49 acceptance, actual WASM/Node and previous numerical/structural/resource tests passed. The subsequent ad266d4 [standard quality](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52313350983) and [opt-in quality](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52313351118) workflows both completed successfully; the large cases remain separately supervised rather than ordinary CI. Downloadable RC unchanged.

```bash
cargo fmt --all --check
cargo clippy --locked --offline --features runtime-scalable-value-experimental --all-targets -- -D warnings
cargo test --locked --offline --features runtime-scalable-value-experimental
python -I -B validation/runtime-native-csc-v1-reference.py > csc-reference.rs
cmp csc-reference.rs src/resource_context_v1/csc-reference-table.rs
python -I -B validation/runtime-native-spmv-v1-reference.py > spmv-reference.rs
cmp spmv-reference.rs src/resource_context_v1/spmv-reference-table.rs
cargo test --locked --offline --release --features runtime-scalable-value-experimental --lib u64_ingress_reference_tests
cargo test --locked --offline --release --features runtime-scalable-value-experimental --lib csc_reference_tests
cargo test --locked --offline --release --features runtime-scalable-value-experimental --lib spmv_reference_tests
cargo test --locked --offline --release --features runtime-scalable-value-experimental --lib u64_ingress_resource_public
cargo test --locked --offline --release --features runtime-scalable-value-experimental --lib csc_resource_public
cargo test --locked --offline --release --features runtime-scalable-value-experimental --lib spmv_resource_public
```

The large cases are ignored by default and run individually under an external process supervisor only when adequate actual memory is available. Do not reinterpret ignored as passed CI or force a large allocation under pressure. See test names in `src/resource_context_v1/{csc-reference-tests,spmv-reference-tests}.rs`.

## 中文说明

原生 U64 索引、F64 数值及统一资源账本共同构成可扩展规范 CSC 稀疏载体。可从任意合法实际索引和数值导入，不是对角特例；导入前原子检查容量、载荷和计算量，按实际块先扣再读写。规范 CSC 视图借用同一任务已验证的三个真实原生所有者，检查指针/行索引、有限非零值、顺序和宽整数形状，逻辑维度不再受旧的 10 万轴/30 万非零固定限制。不能任意临时密集展开，也不伪造外部输入的物理所有权。

通用 CSC 矩阵–向量乘法只需要一个实际输出向量，全列、全实际非零逐项计算，严格普通 F64 独立乘加与非有限检查；无对角特判、额外密集矩阵、隐式精度变化或隐藏再验证。资源与工作量 W=rows+2cols+8nnz 明确，错误报告原坐标并保持原数据不变，失败不产生部分结果。

**真实 100 万阶和 1,000 万阶**对角 CSC 规范结构和通用矩阵–向量乘法均已独立实际验证通过。千万阶实际列指针/行/值共 240,000,008 字节；原非均匀向量与输出共存峰值 400,000,008 字节，完整工作量 276,666,672，逐位结果匹配独立参考，残差 0。矩阵–向量计算实测 461.538ms（含全部独立校核的子进程 2.853s），进程峰值392,984KiB。最终集成优化二进制再次逐位匹配两个规模，千万 SpMV 实测615.449ms、完整子进程3.943s、峰值394,272KiB；真实非对角、带状、不规则及矩形小型矩阵同一泛用路径均通过。Linux 集成815/0/8、旧资源档774/0/2及全部优化公开/资源回归通过，18项旧优化制品逐字节一致，旧原始输出、49/49 验收与真实 WASM/Node 通过；ad266d4 的标准及可选 GitHub Linux/Windows CI 随后全部成功，大型测试仍为独立监督实测；下载 RC 不变。该结果是稀疏矩阵–向量计算，不是千万阶分解或线性方程求解，不是 MATLAB 同机性能比较。下一步迁移共用符号分析、LLᵀ 分解及多 RHS 求解，避免为对角或每一种元件写独立特判。
