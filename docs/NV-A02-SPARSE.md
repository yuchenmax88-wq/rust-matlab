# NV-A02-01 · native sparse COO → CSC → SpMV replay

English | [中文说明](#中文说明)

This is a bounded experimental source path, not a MATLAB-compatible importer, a
new default script language, a dense matrix admission, or a stable file format.
It uses the shared compiler, verified plan and transactional VM. The explicit
`sparse-replay-v1` plan (version 6) consumes two typed, finite binary64 inputs,
compiles one plan, validates and executes it twice, and emits one atomic result
record only if both computations succeed. Version 4/5 and `calc` remain separate.

## Run the reproducible public synthetic cases

```sh
cargo build --locked --offline --release --features runtime-foundation-experimental --bin ruat
python -I -B validation/runtime-sparse-fixtures/generate.py sparse-fixtures
./target/release/ruat runtime-experimental --profile ordinary-f64-v1 sparse-fixtures/sparse-plan.rscript --result Y --plan sparse-replay-v1 --input sparse-fixtures/B-1.nvcoo --input sparse-fixtures/B-2.nvcoo --emit-case 1 --sparse-bytes 324
python -I -B validation/runtime-sparse-replay-v1.py ./target/release/ruat sparse-fixtures sparse-evidence
```

Use the corresponding `.exe` on Windows. Both fixture and evidence destinations
must not exist. The generator reconstructs all 10 positive and 16 negative
synthetic carriers byte-for-byte against the frozen public hashes, including
two 100,000×100,000 diagonal carriers with 100,000 stored entries each. It does
not generate withheld verification inputs.

## Implemented scope

- The binary input carrier is temporary and experimental:
  40-byte little-endian header `<8sQQQQ` (magic `NVCOO1\0\0`, rows, columns,
  triplet count, X length); followed by 24-byte `<QQd` triplets with one-based
  unsigned coordinates and finite F64, then a finite dense vector X. Both
  acquired regular file handles are length/signature/hash checked before body
  allocations; consumed bytes are rehashed and compared before binding.
- One typed COO constructor, immutable sparse/result aliases and one SpMV
  through the same verified instruction execution and transactional state.
  Stable original-ordinal duplicate reduction in column/row order, separate
  binary64 rounded additions/multiplications, exact-zero drop only. No implicit
  legacy CSR adapter, dense square allocation or fallback. Nonfinite
  intermediates refuse; no partial computed record.
- The plan's input descriptors/raw count stay fixed while nonzero pattern,
  values and actual canonical nnz can differ across replay. Explicit case
  selection changes which complete output bits are serialized; both case
  digests and receipts are returned. The plan is in-memory and not a portable
  serialized execution-plan format.
- Resource admission is checked conservatively before reading body payloads.
  `--sparse-bytes` is a lower-only bound for the declared numeric/index backing
  capacities, not all allocator overhead, process RSS or speed; the two-replay
  abstract work and output response bounds are separate. Prior live session
  backings and held selected output are counted, aliases deduplicated. Private
  transactional rebind cannot exceed 128 names or an absolute 8 MiB backing cap.
  Cancellation can refuse serialization without returning a partial record.

## Observed scope of the independently verified Linux experimental source

| Synthetic typed case | Result | Conservative numeric/index admission |
|---|---|---:|
| 3×3 with duplicate/zero cancellation | 2 canonical nonzeros; outputs [3,28,0] and [1,12,0] | 324 B |
| 4×3 rectangular rebind | 4 then 6 canonical nonzeros | 472 B |
| Order-sensitive 2×4 | separately rounded original-order duplicate sums | 412 B |
| 100,000×100,000 sparse identity | 100,000 stored entries; every one of 100,000 selected output words checked for both emit choices | 7,600,008 B |
| Empty 3×4 sparse matrix | zero stored entries, positive-zero output | 120 B |

The large synthetic case admitted 157,802,992 abstract work units under
the existing 200,000,000 cap. Observed tagged numeric backing peak in the
emit-case-1 replay was 7,200,008 bytes; emit-case-2 peak was 6,400,008 bytes.
The response bound was 1,916,384 bytes. These are explicit scope/capacity
receipts, not actual process memory high-water or speed comparisons. The
selected 10¹⁰ logical elements are not allocated; this does not claim arbitrary
10¹⁰-element dense calculation, a general large sparse solve or MATLAB parity.

The final candidate's Linux public verification exercised all five positive
pairs with both emit choices, all five one-byte-short refusals and all
16 negative input/failure prefixes. A separate verifier rebuilt the identical optimized Linux ELF SHA-256
`8fe19a3d793f22ec3840af1421a89f14a8630a74177685c5ec35a3947d755333`
and passed 10 public pair invocations (200,024 selected output words),
16 withheld pair invocations (58 selected output words), 13 one-byte-short
refusals, all 16 negative prefixes and added subnormal, partial-sum overflow,
flags and missing-result controls. 130 intentionally corrupted oracle
records were correctly rejected. Both old v4/v5 release oracles passed.
The withheld labels are not distributed. Cross-platform CI is separate;
no product-wide claim follows from this slice.

## 中文说明

这是有界的原生稀疏实验入口 `sparse-replay-v1`（计划 v6）。复用已有编译器、
执行计划验证器和事务式 VM，而不是另建解释器。两份同签名的自编二进制 COO 数据
和有限 F64 向量，经过同一执行计划两次重绑后，只有全部成功才交付一份完整 JSON；
每个算例的输入、CSC 结构、数值与输出哈希、准入及实际容量收据均可核对。旧
`calc` 与 v4/v5 不变。

在十万阶合成稀疏单位矩阵中，每个输入只存 10 万个非零项（逻辑形状 100,000×100,000，
并没有分配 100 亿个元素）。两个输出各 10 万个字逐位匹配；预计数值/索引 backing
准入 7,600,008 字节，差 1 字节在内核开始前拒绝。实际记录的最大数值 backing
容量 7,200,008 字节（第一组输出保留）、6,400,008 字节（第二组输出保留），
抽象工作量 157,802,992，保持原 2 亿限制。独立验证者重建的实际 Linux 二进制 SHA-256 与研发构建完全一致；公开 10 次双输入调用（200,024 个所选输出字）、保留盲测 16 次调用（58 个所选输出字）、13 个差 1 字节拒绝、16 项异常前缀及额外边界控制通过，130 个故意篡改的参考记录均拒绝。上述是有范围的容量账，不等于进程峰值
内存、通用大型方程组求解、与 MATLAB 的速度对比或完整替代。

支持原始顺序归并重复项、精确零丢弃、列优先普通 binary64 乘加、显式资源准入、
双文件同句柄哈希核验、事务回滚与序列化取消。未支持通用稀疏求解、跨项目持久化、
稀疏 CSR/CSC 格式往返、显式零保留配置或任意 MATLAB 脚本。
