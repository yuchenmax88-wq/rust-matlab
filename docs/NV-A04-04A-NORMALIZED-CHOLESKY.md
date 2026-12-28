# NV-A04-04a — Shared normalized Cholesky application

[中文说明](#中文说明)

This is an opt-in **internal prerequisite** for a future reciprocal one-norm condition estimate. It is not an exposed solver, a condition number, a new factorization, or a speed claim; the downloadable RC is unchanged.

## Architecture

The old native Cholesky solve and the private normalized-column path use the same single triangular body. The old physical RHS path retains its scan, normalization by the source scale, output allocation, adoption, receipts and errors. A normalized inverse probe instead borrows an existing mutable one-dimensional scratch column and applies the inverse of the already factored normalized matrix \( M = A/s \). This avoids constructing a synthetic physical RHS \(s x\), which could underflow and erase a legitimate probe. The implementation retains the original ascending forward and descending backward loops, operation order, signed zero initialization, packed-index checks and native numeric guards.

The private hook handles explicit metadata-only pricing and bounded admission (existing square logical shape policy, work cap at most 40,000,000). It checks the scratch length and all finite values in 256-word chunks before any mutation. Boundary cancellation and diagnostics are separate from the old arithmetic diagnostic. After admission each arithmetic event uses the original body and a fresh solve context; no new numeric allocation, no extra owner scan or hash, no physical RHS receipt, no added post-body commit. The outer caller owns its scratch and must discard partial scratch on arithmetic failure or cancellation. Future estimation must supply its own outer admission, cancellation and atomic commit.

For order n, let q=n(n−1)/2, C=Σ ceil(i/256) for i=0…n−1, and c=ceil(n/256). The precise checked logical work quote is

- dot arithmetic 8q, packed term cursor 8q, scratch term addressing 4q;
- packed row setup 24n, row arithmetic 12n, scratch row addressing 8n;
- body polls 2n+2C; finite check n; boundary polls c+2;
- fixed logical metadata 512+64n.

The actual tests cover n=1 (626 work), n=3 (912 work), and n=260 (703,300 work, 1,044 body and four boundary polls). These are logical counters, not measured CPU time or RSS.

## Independent evidence

The frozen pre-extraction direct baseline covered 18 factors and 50 solves, 74 tiny and eight large cancellation cuts, and nine one-short admissions. After extraction all 55 raw factor/solution files and 286 sorted original direct markers matched byte for byte in the feature-on candidate.

Separate numerical verification used 97 normalized probes: 83 successful applications and 14 arithmetic refusals. It exercised 292 boundary and 664 body cancellation cuts, 38 malformed-input/cap/boundary controls and eight sequence actions. Signed-zero, min-subnormal-scale identity, late divide overflow, reverse affine ownership and second dot chunks were included. A second resource verifier exercised exact bounds, invalid private authority, shape, non-finite scratch, all tiny cancellation prefixes and selected second chunks. The public synthetic resource tests are included in the source; held-out reference vectors and observer code are not published.

Reproduce the public resource controls:

```sh
cargo test --locked --offline --release --features runtime-condition-experimental --lib normalized_resource_ -- --nocapture --test-threads=1
cargo clippy --locked --offline --features runtime-condition-experimental --all-targets -- -D warnings
cargo test --locked --offline --features runtime-condition-experimental
```

The full Linux feature suite passed 853 tests, with zero failures and two ignored; all-target strict Clippy passed. The full legacy artifact and optimized public gates are reported separately.

On Linux, both optimized public resource tests passed. All 15 previous release artifacts retained their exact SHA-256 (the dispatcher harness also compared byte for byte), all previous raw outputs, diagnostics and exit codes matched, including the 277 dispatcher markers. Default 733/0/2, 49/49 numerical acceptance and offline Node/WASM checks passed; previous opt-in suites 810, 827, 838, 842, 844, 846 and 851 passed with zero failures and two ignored each. Feature-on optimized dispatcher markers (277) and all seven prior native examples/validators also matched. Windows CI for the new feature is a separate qualification.

## 中文说明

A04-04a 是后续矩阵一范数条件数估计所需的**内部基础层**，并非已完成的条件数算法、公开求解接口或性能对比，不改变已发布 RC。原物理右端求解及新的归一化列作用只共享一个三角计算实现，保留原计算顺序、符号零、压缩下三角索引检查和数值诊断。新的私有接口直接对既有分解的归一化矩阵 M=A/s 作逆作用，避免构造可能下溢的物理右端 s×x。

借用调用者已有工作向量，先检查形状、工作量预算与有限性，256 字一块取消；无额外数值分配、原始输入扫描、哈希、物理右端收据或自动回退。发生中途数值错误需由未来外层事务丢弃部分工作向量。n=1、3、260 的实际逻辑报价分别为 626、912、703300；最后一项含 1044 次内核和 4 次边界轮询，非耗时或内存实测。

独立验收实测 97 组归一化探针（83 成功、14 合法拒绝）、956 个真实取消切点（292 边界、664 内核）、38 项边界控制及 8 次序列操作。既有 18 组分解、50 次求解、55 个原始文件和 286 条原始记录完全一致。另有独立资源和边界验证。仓库内包含可复跑的公开合成资源测试，不公开保留集。后续再完成真实条件估计、秩亏求解和通用稀疏分解；不会因本阶段通过而宣称已具备这些功能。

Linux 新特性全量 853 项通过、0 失败、2 忽略，严格 Clippy 通过。旧制品及优化版公开门禁另列。

Linux 优化版公开资源测试 2/2 通过；15 项旧制品 SHA-256 精确一致（调度测试程序另作逐字节比较），旧版原始结果、诊断与退出码完全一致，包括调度器 277 条记录。默认 733/0/2，49/49 数值验收及离线 Node/WASM 检查通过；既有可选特性 810、827、838、842、844、846、851 项通过，均 0 失败、2 忽略。新特性开启后的优化版调度记录 277 条及七个旧例程/校验器也完全一致。Windows 新特性 CI 独立验收。
