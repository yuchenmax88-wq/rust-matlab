# Projected exact-original defect refinement (N2d6b)

**Current policy:** N2d6c subsequently migrates this exact solver to the [unified native default](NV-NATIVE-MNA-UNIFIED-DEFAULT.md). This document preserves the historical opt-in stage.

The existing exact-original GMRES defect policy correctly refused some coupled
systems when a mathematically forced zero coordinate retained tiny nonzero
numerical drift. Its exact local relative residual stays 1 even when the
absolute residual decreases. A strict descent check must not pretend those
ratios decrease.

The explicit `NativeMnaDirectionProfileV1::ExactOriginalProjectedDefectRefinement`
reuses the same solver. After the existing coupled GMRES correction and private
RN proposal, the shared exact singleton proof changes only mathematically
forced, exactly representable coordinates. Approximate solver values are not
proof. The unchanged current candidate is the baseline; actual paid final
comparison, strict original merit descent, normalized original residual
recheck and terminal original/physical audit remain mandatory. Already adequate
candidates do not run a further projection or correction. The same existing
working scratch and plan are reused; partial proof, compare and private adoption
progress are recorded on failure rather than fabricated as a published state.

## Explicit CLI

```sh
cargo build --locked --offline --release --bin ruat
target/release/ruat native-physics validation/native-vccs-physical/fixtures/unequal.txt \
  --format text --projected-defect --observe-all \
  --resident-bytes 134217728 --work-credits 1000000000 \
  --payload-bytes 33554432 --metadata-bytes 1000000 --owner-slots 96 \
  --pin-slots 128 --reservation-slots 48 --input-bytes 65536 --response-bytes 1048576
```

The same explicit policy works with the existing `--physical-refinement`
option, same canonical raw schema 2 or 3 and truthful
`exact-original-projected-defect-refinement` policy label. The shared Rust
decoder recognizes both known labels. The old default, single-output and live
selected-series policy are not silently migrated in this stage; the new flag
rejects single and live-series use before I/O.

## Actual independent evidence

Actual debug and optimized independent resource tests each passed four groups
including genuine partial proof/compare/adopt, actual cancellation/cleanup,
one-short and old/new native comparison. The original unequal and signed
changing-rail VCCS cases both now complete three authentic accepted states with
the unchanged current predictor, binary/text and strict/refined modes; the old
default comparator still returns its genuine two-state prefix byte-for-byte.
Independent numerical/energy references use the original authored inputs, no
future guess or tolerance change.

Generic anchor/permuted coupled sparse cases move from genuine old ratio 1
refusal to actual new exact original ratio 0. A connected optimized sparse
solve with 100,001 unknowns and 300,000 nonzeros also moved from old refusal
1→1 to projected actual strict original ratio 0, with two genuine proof sweeps,
one proved/changed coordinate, 10,499,996 actual proof work credits and the
unchanged normalized original residual recheck. Every actual value was
independently scored. Nonrepresentable and inconsistent equations never get
fictional proofs.

Actual debug CLI 24 entries and optimized 25 entries passed independent scoring;
all 24 common outcomes and 93 common actual raw/status files were identical.
The optimized CLI additionally covered a connected 100k controlled-source
equilibrium range. In eight previously passing binary/text small cases the
actual same-binary comparison produced identical raw numerical results, logical
work and peak native ledger allocation; only the 10-byte longer policy label
changes the raw header. Cost depends on the problem. No wall-clock throughput,
universal convergence or MATLAB performance claim. Next: deliberately migrate
the single unified default after verified correctness and resource comparisons,
keeping the old policy only as an explicit independent comparator.

## Recovered-source final clean gate

The exact audited production source was restored from its verified source
archives after a cloud reset; the two public integration tests were rebuilt
from the independent frozen evidence. The fresh source passed both public
tests, **1,234 default / 1,272 expanded tests, 0 failures** (41 ignored in
each suite, separate explicit large proof above), strict fmt and Clippy
(default, no-default CLI, expanded union), 49 independent acceptance checks,
release build and offline WASM/Node/CLI smoke. Fresh release verification
passed all 25 projected CLI cases including the 100k-node range.
The old RC and genuine storage-refusal recorded streams matched the
existing public fixtures byte-for-byte. GitHub CI is a separate gate.

## 中文说明

新显式通用投影缺陷修正复用同一原生求解器，在真实私有耦合修正候选上
使用既有精确数学单例证明，只改变真正强制且可表示的坐标。原始当前候选、
严格原坐标缺陷下降、归一化重检、物理审核和容差保持不变。充分候选不再
运行额外证明；失败、取消和部分私有采用进度如实记录，不伪造发布状态。

之前真实失败的两类变动控制电压BDF2，显式新策略下文本/二进制及严格/修正
输出全部完整接受3步，独立数值与能量评分通过。旧默认仍真实复现2步拒绝，
仅为诊断对照。真实连通100,001未知量、300,000非零项通用稀疏优化算例旧
策略1→1拒绝，新策略实际原缺陷1→0，真实全部值与归一化重检通过。调试/
优化各4组资源、CLI24/25项通过；93份共同实际输出逐字节一致。下一阶段
在完成全面回归及真实资源账目评估后统一默认，不冒充MATLAB等价或速度优势。

恢复后干净门禁：默认1234、扩展1272项通过，0失败，各41项忽略；49项独立验收、离线WASM/Node/CLI与新Release 25项专项通过，原RC及真实储能拒绝记录逐字节一致。远端CI另行核验。
