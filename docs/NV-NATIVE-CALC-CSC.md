# Native canonical CSC in the primary calculation engine (N7a1)

The primary `ruat calc` typed compiler and VM now accept canonical compressed sparse column (CSC) F64 input. It uses the existing resource-ledger canonical validator and native SpMV kernel, not the previous experimental sparse evaluator. The sparse matrix has three immutable numerical owners (column pointers, row indices, values), not an allocation of `rows * cols`. A local alias retains those same owners. The same named file path is imported and numerically validated once; different paths with equal bytes remain distinct sources.

## Run an actual sparse calculation

Use the independently generated small 3×4 synthetic equation. This Python snippet writes the documented input format directly (no third-party package):

```python
import struct
from pathlib import Path

def u64(xs):
    return struct.pack('<' + 'Q' * len(xs), *xs)

def f64(xs):
    return struct.pack('<' + 'd' * len(xs), *xs)

Path('A.nvcsc').write_bytes(b'NVCSC001' + u64([3,4,5])
    + u64([0,2,2,3,5]) + u64([0,2,1,0,2]) + f64([2,-1,3,4,0.5]))
Path('b.nvdense').write_bytes(b'NVDENSE1' + u64([4,1]) + f64([1,2,-1,4]))
Path('c.nvdense').write_bytes(b'NVDENSE1' + u64([4,1]) + f64([-2,0,2,6]))
Path('example.rscript').write_text('Alias=A;x=spmv(Alias,b);y=spmv(A,c);out=x+y;')
```

```sh
cargo build --release --locked --offline --bin ruat
target/release/ruat calc example.rscript --native-input A=A.nvcsc \
  --native-input b=b.nvdense --native-input c=c.nvdense --result out \
  --resident-bytes 536870912 --work-credits 4000000000 \
  --payload-bytes 67108864 --metadata-bytes 67108864
```

The actual dense result is `[38,3,6]`, computed from `x=[18,-3,1]` and `y=[20,6,5]`. The same program can stream dense output with `--output result.nvdense --disk-bytes 16777216`. Inline and streamed output both carry actual canonical-source owner identities, allocated capacities, completed validation work, and actual shared SpMV calls/work. `input_owners` counts physical numerical owners; for this example it is five, three CSC plus two dense. No sparse-to-dense conversion is performed.

## Wire and scope

`NVCSC001`: eight-byte magic, three little-endian u64 words (`rows`, `cols`, `nnz`), then `cols+1` u64 zero-based column offsets, `nnz` u64 zero-based row indices, and `nnz` binary64 values. Exact extent is `32+8*(cols+1+2*nnz)`. Canonical validation requires sorted unique rows in each column, valid monotone pointers, finite nonzero stored numbers. Invalid files refuse with actual typed cause, index/column/raw bits when applicable, no sorting, normalization, duplicate summation or fallback. Numerical memory and work are admitted based on actual stored arrays, not the hypothetical dense matrix. Zero stored values are omitted; zero axes use the actual `NVARRAY1` dense vector/output carrier where necessary.

Current verified scope is fresh straight-line primary calc, canonical sparse input, aliasing, and SpMV followed by admitted dense operations. CSC arithmetic/selection/serialization, persistent CSC session values, structured sparse control flow and fast/FMA combined with CSC are explicitly refused, not routed to another engine. [N7a2 adds true reusable sparse LU factor/solve](NV-NATIVE-CALC-CSC-LU.md) via this same compiler and resource ledger. This stage does not claim MATLAB syntax/format equivalence or general toolbox parity.

Run the independent verification on the real executable:

```sh
python -B validation/native-csc-calc-v/score.py target/release/ruat target/csc-proof-new --scale
```

## 简体中文

N7a1 将真实原生 CSC 稀疏矩阵接入主计算编译器和统一 VM，复用已有规范矩阵验证器、资源账本及稀疏矩阵向量乘法，不再依赖旧隔离解释器。CSC 只保存列指针、行索引和数值三份实际数组，不申请 `rows×cols` 稠密矩阵。相同文件路径只实际导入/数值验证一次，别名共享真实所有者，不同路径即使内容相同仍保留不同所有者。上方脚本可直接生成可运行的输入和小型工程计算示例，输出为 `[38,3,6]`。通过 `--output` 直接流式写入稠密结果。错误含实际输入位置或规范化失败细节，不静默排序、删零或合并重复项。资源预算根据真实存储与实际运算计量。

本阶段为新启动的一次主 calc、CSC输入、普通脚本别名、稀疏矩阵向量乘法及后续稠密运算。零维使用合法 NVARRAY1；不支持的 CSC 运算、CSC 输出、持久化会话或复杂控制流明确拒绝，不回退旧内核。[N7a2已接入同一个主计算引擎的可复用稀疏 LU 分解及求解](NV-NATIVE-CALC-CSC-LU.md#简体中文)。不是正式 MATLAB 等价承诺。

## Verified numerical scale (2027-01-02)

The independent actual CLI oracle checked all **48/48 cases**: 16 genuine results and 32 explicit typed failures. Its two large cases checked every value against independent exact rational calculations:

- Connected **100,003 × 100,003**, 300,007 actual nonzeros. One real canonical validation, two real SpMV calls and a dense addition; every one of 100,003 result words matched. Whole CLI execution including file ingress and output: 0.029044 s on cloud Linux, logical ledger peak 9,600,264 bytes, work spent 10,400,269 credits. Output 800,048 bytes, SHA256 `9c57068f722c2f39604b6eac01c7632853877eea6ceee6f02fa7ee065e23d2c1`.
- Rectangular **100,003 × 100,001**, only three stored nonzeros, every 100,003 actual output word checked. Whole CLI 0.010542 s on cloud Linux, logical peak 2,400,096 bytes, actual work 1,400,080 credits. Output SHA256 `15fa7af259d621a79c2b072a78a60b59545fa964f8ce9909478eadbe24aa0101`. No allocation of the roughly 80 GB dense equivalent.

These are specific sparse synthetic workloads, not a same-hardware MATLAB comparison or arbitrary-matrix performance guarantee. The ledger's logical peak is not process RSS. Separate fresh optimized runs returned the same complete hashes and typed receipts for all 48 cases. Standard Debug, O3, and direct optimized 1 MiB stacks passed all 10 focused resource/role groups. Cloud Linux full regression: **1,908 default / 1,946 expanded tests, zero failures**, 88 explicitly ignored; 49 acceptance checks, three strict Clippy configurations, 84 schema9 + 92 schema8 + 29 schema7 old actual raw files and 173 historical raw groups byte-exact. Actual earlier large MNA/CSC/trajectory and offline WASM 45 general projection cases passed. Canonical native release 8,978,824 B under 9 MiB, SHA256 `24d8bab7976f1e19ca40b1a636b43e81bddd54bc992c1a79775a18f9f9be6fbf`. Offline artifacts reproduce byte-for-byte within this candidate; native physics viewer unchanged. Workbench behavior passed, its new binary hash reflects the current source.

Earlier N6b3 Windows CI was not green: dedicated optimized adaptive controller scale succeeded, but the subsequent file-resource Debug cap/sink test stack overflowed. This stage splits the genuine fixture boundary operations to remove unnecessary large temporary result retention, retaining each of 42 response, 42 payload, and 22 sink cases and every assertion. Local standard and optimized regressions passed; Windows retest is pending. A new cross-platform CI job runs the independent actual CSC CLI, including both large cases.

[Actual scores](../validation/native-csc-calc-v/actual/ACTUAL-CLI-SCORE.json) · [Real small stdout](../validation/native-csc-calc-v/actual/rect_stream/stdout.json) · [Actual connected 100003 receipt](../validation/native-csc-calc-v/actual/true_connected_100003/stdout.json) · [Actual rare rectangular receipt](../validation/native-csc-calc-v/actual/true_rectangular_rare_3/stdout.json) · [Full gate record](../validation/native-csc-calc-v/actual/ACTUAL-GATES.json).

### 实际规模和验收

48/48独立真实CLI工况通过（16成功、32类型化失败）。连通100,003阶、300,007非零值矩阵，实际一次规范验证、两次SpMV与一次稠密相加，输出100,003个值逐位核对；包括读写文件的云Linux实测约0.029044秒、逻辑账本峰值9,600,264字节。100,003×100,001仅三非零矩阵同样实际输出并逐值核对全部100,003个值，约0.010542秒、逻辑峰值2,400,096字节，未申请约80GB等价稠密存储。两次独立优化实跑48项哈希及回执完全一致。仅为特定合成稀疏算例、非MATLAB对拍，账本峰值不是进程RSS。

默认1,908、扩展1,946项零失败，88项明确忽略；10项专项标准Debug/O3/直接优化1MiB通过，49项验收、三套严格Clippy、84/92/29份旧格式与173组历史原始输出逐字节、旧大型规模及离线WASM通过。原生发布构建8,978,824字节。上一轮N6b3 Windows优化控制器专项成功但Debug文件资源边界栈溢出，本轮拆分测试阶段，保留42+42+22真实边界及所有断言、不改变栈大小或数值条件。本地回归通过，远端Windows仍待实际验证。
