# Shared current-controlled sources (N2d8)

Native MNA adds two canonical source kinds: tag 8 CCCS and tag 9 CCVS. A
packed topology record is [tag, output+, output-, sense_branch_ordinal,
U64::MAX]. The reference is a zero-based branch ordinal in deterministic
authored order of devices owning a branch-current unknown; it is neither a node
number nor a device record ordinal. The control current is the actual
signed A value at nodes+ordinal, oriented from that branch's positive to
negative terminal. Forward and well-conditioned self/coupled references are
legitimate. Invalid ordinal/sentinel is a typed source refusal. The source
catalog is scanned once; a paid deferred maximum reference check avoids a
mapping allocation or per-device scan. Dense suffix lookup is checked and
bounded by the authentic branch count.

CCCS takes a finite signed dimensionless gain, stamps ±gain*I_sense only
at output KCL rows and creates no branch. CCVS takes a finite signed
transresistance (ohm), stamps actual branch current at output KCL, creates
one branch current unknown (A) and one equation Vout−gain*I_sense=0 (V).
Both reuse the shared current-controlled formulas and existing sparse CSC
deduplication, residual/Jacobian, nonlinear solver and current predictor.
Sense does not inject current into the measured branch. Signed source
delivery/absorption participates in the same physical KCL, power and energy
audit. CCVS voltage law is checked using outward interval bounds under the
existing strict relative guard; no solver fallback or tolerance relaxation.

Both native NVMNA001 binary and SI text carriers use the same solver. Text
uses CCCS or CCVS, branch token b0, b1, ... (canonical decimal, no leading
zeros), and dimensionless 1 or ohm. Gain drive is explicitly rejected; the
existing independent current/voltage source drive scope is unchanged. Native
public evaluation supports existing Static/Initial/BE/BDF2 and physical
Initial/BE/BDF2; no new Event or Static physical scope is claimed. The older
legacy DC-only whitelist is unchanged.

## Real resource contract

The old device tariff remains unchanged. Source extra16 discovered and paid
before reading branch/sentinel words, Count extra8, Emit extra16, evaluator
extra64 after the drive cursor, physical extra32 for CCCS and extra64 for CCVS
before actual branch current reading. Admission uses the paid prior count and
checked extension; no extra resource owner. Independent tests cover actual
forward references, CSC dedup, exact old comparator fees, one-short source
and physical limits, invalid/overflow references and gain drive, and seven
actual paid cancellation boundaries, with no leaked owner. An explicit
100k-forward-reference bind test independently checks linear source tariff
3.2M work and 200k actions and no copying.

## Actual independent verification

Optimized Linux executable SHA256
8e834c53a14d7dcae5b52037ea221ccca892805809cd946bc4da695b940282a0
passed 51 independently frozen outcomes: 30 genuine complete small
binary/text cases, 2 real selected scale cases, and 19 typed malformed
refusals. Positive, negative, signed zero, reverse sense, forward, self and
coupled controls scored against independent Fraction voltage/current, KCL,
signed source power and storage/energy. Four mixed RC/RLC equal/unequal BDF2
trajectories complete under the actual current predictor in both carriers.
The genuine wide deck has 100,002 electrical nodes, 200,004 unknowns,
400,002 records and 200,000 controls sensing the last branch ordinal 100001.
Actual three equilibrium states produced 15 boundary plus six last-branch
observations with logical peak resident 66,400,760 bytes. Actual work
1,352,030,671 and 1,352,030,599 for the two selections. This is logical
admission/verification, not a throughput or universal convergence claim.

Reproduce:

    python -B validation/native-current-controlled/verify_current_control.py target/release/ruat --logs /tmp/native-current-controlled --scale range

[Independent fixtures and reference](../validation/native-current-controlled/).

## Local quality gate

Default 1,250 and expanded 1,288 tests passed, zero failures (42 ignored in
each configuration; the new genuine 100k source-bind gate is separately
executed in Debug and optimized Release, both passed). Five new public tests plus one actual seven-boundary cancellation
test run in both suites. Strict fmt/Clippy, no-default CLI, 49 independent
acceptance checks, release and offline WASM/Node and CLI smoke passed.
The previous 168 unified-default groups and 25 VCVS cases were re-run and
passed on the same optimized executable; all 51 current-controlled cases
also re-ran. The old RC6 and genuine RC18 strict refusal streams remained
byte-identical. GitHub CI is a separate gate.

## 中文说明

CCCS（电流控制电流源）和CCVS（电流控制电压源）使用真实全局支路顺序引用，
感测电流来自原支路的实际 A 值，非节点值或器件序号。不增加测量支路电流、不做
二次搜索或额外索引表。CCCS 无新未知量，CCVS 真实增加 A 支路未知量与 V 方程行。
所有器件共用稀疏印章、求解器、当前预测与原有严格物理审核。增益支持有限正、
负与有符号零；非法支路/单位/增益时变驱动明确拒绝。实际51项专项零失败，
包含32完整算例、19项非法输入拒绝。固定及不等步RC/RLC动态轨迹两种载体完整
通过；真实100002节点、200004未知量、400002器件、200000控制引用和3个
实际平衡状态，通过21项选定观测。并非全工具箱兼容或速度保证。
