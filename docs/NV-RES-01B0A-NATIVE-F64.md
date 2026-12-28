# NV-RES-01b.0a — Native finite F64 vector ownership and real scalar computation

[中文说明](#中文说明) · [Resource architecture](NUMVERIS-ADAPTIVE-RESOURCE-ARCHITECTURE.md) · [Independent scale acceptance gates](NV-RES-NUMERIC-SCALE-GATES.md)

The first scalable numerical carrier is an opt-in native Rust API under `runtime-scalable-value-experimental`, depending on the shared `runtime-resource-context-experimental` ledger. It uses a real native `Vec<f64>` in the same checked allocation/ownership transaction as immutable bytes. This is not the old capped Handle/Value or MATLAB script runtime. It does not reinterpret a byte buffer or introduce an alternate numerical engine. Default behavior, downloadable RC, original matrix/solver caps and old numerical artifacts remain separate. A native finite vector can now exceed the historical 100,000-element policy under explicitly admitted real resource budgets.

## API and arithmetic

Concrete opaque `TrackedF64V1` and `PinnedF64V1` expose a finite binary64 contiguous column-vector descriptor, logical shape [n,1], including n=0, actual capacity in elements and bytes, and a nonforgeable context-local owner authority. Jobs use `allocate_f64_fill`, `copy_f64_with_patch` (typed element ranges, scalar patch), `scale_f64`, and `pin_f64`. Existing byte and F64 owners share one ledger, generation namespace, context/job limits and immutable alias ownership. Each real owner is charged full actual native capacity once globally and once per distinct job pin, with no claim about external untracked storage. Source/target coexist, no extra scratch, reinterpretation, scratch byte arrays or hidden full copy.

Every request counts logical bytes as checked wide n×8, then enforces actual addressability, typed actual Vec capacity in bytes, resource/work/headroom and owner shell admission. Native capacity inspection precedes actual read/initialization; each term is debited in chunks of at most 256 elements. Finite scalar fill W=n, selected scalar patch W=2n−p (read+write only unpatched elements), full scale W=4n (source read, ordinary binary64 multiply, finite result check, output write). The ordinary scale allows IEEE signed zero, subnormal and underflow to signed zero, no FMA/reassociation or certified arithmetic claim. Nonfinite scalar inputs and actual first nonfinite result are typed refusals with exact raw bits/index; prepaid work stays spent; the original owner and complete old output remain intact. A single independently admitted native buffer is committed only after complete initialized finite data. Actual Vec drop precedes global logical capacity release. No public mutable access, user-supplied generic trait, implicit profile switch, arbitrary-size safety guarantee or untracked adoption.

## Actual 1M and 10M nonconstant computation

Independent frozen Python exact dyadic/RNE and streaming SHA references, generated independently before implementation, were compared against actual native Rust outputs. Each separately supervised Linux cloud process used an explicit finite 256 MiB numeric budget and 512 MiB child-only address-space limit; no cgroup completeness claim. The test fills 1.25, patches the middle floor(n/3) elements to −2.5, then scales the full actual nonconstant vector by 0.5. Every output word is independently checked, original fill and patched source hashes checked unchanged; energy numerator and denominator independently checked with zero residual. The expected reference is streamed, not a second full expected array.

| Actual elements | Actual capacity each native vector | Logical two-owner peak | Exact total work credits | Exact energy | Actual process peak RSS | Scale kernel elapsed |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000,000 | 8,000,000 B | 16,000,000 B | 6,666,667 | 49,999,975/64 | 17,452 KiB | 3.029 ms |
| 10,000,000 | 80,000,000 B | 160,000,000 B | 66,666,667 | 499,999,975/64 | 158,052 KiB | 35.141 ms |

Both runs completed, zero residual; distinct actual allocated capacity and work were verified. Output SHA-256 LE words: 1M `09e5f8b7e0e2e1213c47c817f2f35363bca5d19ac8b19c2f0794ceaa32729f5c`; 10M `788c1490f6f4b43a9c6b095afc6fd8cd67dd264111df974cfb57bf954464265e`. Full supervised child wall times including verification were 0.203 and 1.713 seconds. At 10M, per-operation fill 24.415 ms, patch 31.763 ms, scale 35.141 ms; these are individual process observations, not a MATLAB comparison or performance guarantee. RSS is separately sampled Linux child `ru_maxrss`, not inferred from logical capacity; allocator/runtime metadata are distinct. The scale run passed with the declared explicit budget, not a proof that the Linux observation provider sees all hardware limits.

A second supervised run of the final integrated optimized repository binary (both new features enabled) reproduced both exact hashes, energy numerators, residual zero, actual capacities and work. Its 1M/10M child wall times were 0.176s/1.952s with peak RSS 18,892/159,476 KiB; 10M scale elapsed 61.405ms (fill 55.696ms, patch 83.673ms). This timing variability is reported, not hidden or converted into a speed claim.

Independent optimized public suite covered 87 independently rounded binary64 products (78 finite, 9 overflow) with typed scalar/range/representation/ownership errors, actual paid work and result bits. The separately executed 1M and 10M tests are ignored in ordinary CI so low-memory hosts are not forced to allocate. Independent actual resource proof 8 groups (combined previous and new 43/43 optimized actual tests) verifies actual capacity in element and byte units, alias ownership, signed zero/underflow, first overflow with paid prefix retained, actual allocation excess/pressure, concurrent work/reservations, cancel before/after copies and native storage drop before logical release. Fixed logical context/operation roles remain checked: old ordinary role4096, F64 role3840, source-bind role3504, refresh role3650; owner role88 within256. No physical-memory claim follows from these metadata logical allowances.

Final Linux integrated typed+partial-probe feature run passed strict formatting, Clippy and 788 full tests (0 failed, 4 ignored, including both separately executed large cases). Incumbent resource-only feature independently passed 774/0/2. Actual optimized public F64 3/3 with two large tests ignored by default, resource 8/8, Linux synthetic parser group and public actual 2/2 passed. Canonical public generators reproduce exactly.

All 16 incumbent optimized artifacts plus separately tracked C2 and sparse 01c optimized executables (18 total) regenerated byte-identical. Old raw17/host/max, dispatcher markers, default quality and 49/49 acceptance, actual WASM/Node and prior numerical/structural/resource tests passed. The 64e4dd7 checkpoint subsequently passed both [standard quality](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52308974853) and [opt-in quality](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52308974840), including the new Windows and Linux scalable-value/observation jobs. These CI jobs do not run the ignored million-scale cases. Downloadable RC unchanged.

## Reproduce

```bash
python -I -B validation/runtime-f64-vector-v1-reference.py > f64-reference.rs
cmp f64-reference.rs src/resource_context_v1/f64-reference-table.rs
cargo fmt --all --check
cargo clippy --locked --offline --features runtime-scalable-value-experimental --all-targets -- -D warnings
cargo test --locked --offline --features runtime-scalable-value-experimental
cargo test --locked --offline --release --features runtime-scalable-value-experimental --lib public_f64_
cargo test --locked --offline --release --features runtime-scalable-value-experimental --lib f64_resource_public
```

For a supervised machine with adequate real memory, run the ignored 1M and 10M tests separately. Their internal numeric context has a finite 256 MiB cap; use an external process limit and explicit resource policy appropriate to the test environment. Do not force the workload if resources are insufficient.

```bash
cargo test --locked --offline --release --features runtime-scalable-value-experimental --lib -- --ignored --exact resource_context_v1::ledger_v1::f64_reference_tests::public_f64_scale_1m --nocapture
cargo test --locked --offline --release --features runtime-scalable-value-experimental --lib -- --ignored --exact resource_context_v1::ledger_v1::f64_reference_tests::public_f64_scale_10m --nocapture
```

## 中文说明

这是统一资源账本承载的真实原生 F64 数值向量，不是空矩阵或压缩假数据。有限标量填充、真实范围补丁与全向量缩放复用统一分配/所有权/资源事务；新旧物理所有者共存完整计价，实际容量按元素和字节双核对，取消与非有限结果不产生半成品，原始数据和别名保持不变。

独立实际 **100 万和 1,000 万元素** 非恒定计算均成功。10M 实际每个向量 80,000,000 字节，两个向量逻辑峰值 160,000,000 字节，逐个原始数值逐位对照独立参考，残差 0、精确能量 499999975/64、工作量 66,666,667。云端实测进程峰值 158,052 KiB（约 154 MiB），缩放单操作 35.141ms；含全部流式验证的子进程时间 1.713s。使用用户显式有限 256 MiB 数值预算和仅限测试子进程 512 MiB 地址空间约束，未假设 cgroup 可见或真实硬件完全自动探测。完整 Linux 集成 788/0/4、旧资源档 774/0/2，严格格式及 Clippy 通过；18项旧优化制品逐字节一致、旧原始输出及49/49、真实 WASM/Node通过，下载 RC 不变。两项大型测试默认忽略，已在受监督真实进程单独完成。最终集成优化二进制再次实测，两个规模哈希、容量、总工作量与残差均精确相同；千万缩放61.405ms，完整子进程1.952s、峰值159,476KiB，两次真实运行时间差异明确记录。没有 MATLAB 同机性能比较，不能当作通用千万阶稀疏求解完成。

64e4dd7 的 GitHub 标准与可选质量门禁随后全部通过，包括新增 Windows 与 Linux 可扩展载体/探测任务（大型测试仍未纳入普通 CI）。下一阶段是真实原生 U64 索引及任意规范 CSC 数据，不只做对角特判；建立通用稀疏矩阵–向量计算，再迁移符号、数值分解和求解，逐步突破旧的10万阶固定边界。
