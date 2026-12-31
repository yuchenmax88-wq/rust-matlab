# Unified native physical solver default (N2d6c)

Every native physical user-facing host now uses the same projected exact-original
defect refinement engine: binary/text single (V1), raw all/range (V2),
physically refined all/range (V3), and the live strict/refined series. This is a
routing and policy consolidation, not a new numerical solver. The shared existing
proof, current predictor, original residual and physical acceptance standards
are unchanged. There is no fallback. The actual policy label is
`exact-original-projected-defect-refinement` in each raw schema.

Use the usual `native-physics` command and explicit resource budgets; no extra
flag is needed. The old `--projected-defect` spelling remains an alias only for
raw range/all (as previously). The old policy is now a diagnostic comparator,
explicitly selected by `--original-defect` in raw single/range/all and refined
raw range/all. Duplicate or conflicting flags are rejected before file access.
Neither policy override is legal in live-series mode. Current Rust default
wrappers likewise select projected; explicit original comparator wrappers are
named with `original`. Old fixture streams can still be audited byte-for-byte.

## Independent evidence

- Actual optimized executable `e17894f820a6fed43d19da0ee4c10f18492c1fd8e1dbadb8f4de7be720eb8592`:
  168 independently scored groups, 184 genuine CLI invocations, zero failures.
  All 48 explicit-original comparators and 44 default raw comparators exactly
  match the real frozen predecessor outputs. Both carriers, raw V1/2/3,
  selected live series and invalid flags independently checked.
- The two previously refused Linux changing-rail VCCS cases pass under the new default
  with the same real current predictor. RC18 strict still genuinely refuses
  ordinal 8 (8 accepted/emitted, StorageLaw); explicitly refined RC18 completes
  18 states, one actual physical repair at ordinal 8, independently scored.
  Strict mode must not claim a complete trajectory.
- Independent R replay: six real paired runs / 12 invocations passed, including
  100,000-node connected equilibrium, five states and four observations each;
  identical logical work 2,223,944,492 and peak resident allocation 72,800,288
  bytes, same actual values and owner identities, zero directions. Only the
  truthful longer policy label costs 10 bytes in the output. These are actual
  logical receipts, not a timing or general throughput claim.
- Four existing migrated Python quality gates (bounded/projected/refined/live)
  pass, with genuine scale and original raw diagnostic comparisons.
  Reproduction: [independent V/R validation](../validation/native-unified-default/).

## Local quality gate

On Linux: default 1,238 / expanded 1,276 tests passed, zero failures
(41 ignored in each configuration). The four new public resource/boundary
tests ran in both configurations. Strict fmt/Clippy, no-default CLI check,
release, the existing 49-case independent acceptance, offline WASM/Node,
and native CLI smoke all passed. Original RC6 and RC18 strict refusal
streams reproduced byte-for-byte under the explicit original comparator.

## Cross-platform qualification

The parent standard Linux CI passed. Its Windows test exposed an
over-specified regression: a real original-policy unequal VCCS solve was
accepted with genuine strict merit descent and a valid physical audit, rather
than refused as in the Linux oracle. A refusal is not the mathematical
requirement. Cross-platform Rust tests must score a genuinely accepted
original solution or a genuine typed refusal, verify the projected solution,
and preserve exact Linux historical byte comparisons. The independent frozen
CLI evidence above is Linux, not a cross-platform bit-exact claim. GitHub
Windows verification remains a separate gate.

## 中文

统一默认物理求解策略：V1单量、V2原始范围/全量、V3物理修正、实时严格/修正序列
全部使用同一现有通用投影缺陷修正器。无需额外开关，没有新增求解器、自动回退或
容差放宽。旧策略只允许显式原始诊断比较，既有真实证据不变。实际独立168组、
184次CLI调用及资源六组12次全部通过。真实10万节点平衡算例工作量、峰值内存、
结果和所有者标识一致，仅策略标签输出多10字节。RC18严格模式仍真实拒绝序号8，
修正模式实际完成18步并保留真实修正记录；不宣称无限规模或全场景收敛。
