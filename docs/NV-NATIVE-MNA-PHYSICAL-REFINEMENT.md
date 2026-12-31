# Bounded physical-equation refinement (N2d5a)

This lower native API explicitly opts into one additional correction of a
genuine transient storage-law failure. It does not create a new solver,
modify the ordinary IEEE F64 path, relax the absolute nonlinear or
relative physical tolerance, or alter the existing CLI/NDJSON protocol.

## Why this is necessary

At the eighth target of the public driven-RC failure fixture, the
represented history is V7 = 1 - 2^-51. With R=C=h=1 and source
current 1, the equations are V+i=1 and i=V-V7. The exact
represented-history target is V=1-2^-52, i=2^-52, both
binary64-representable. The old ordinary absolute-tolerance terminal had
authentic voltage 1-2^-52 and branch 2^-51; both residuals were 2^-52
with zero residual enclosure errors. Its strict local constitutive law
correctly refused the second component. The original failure fixture
still records the eight genuine accepted states and the strict refusal;
it is not relabelled as a complete calculation.

The new explicit lane uses the same authenticated current, actual
original CSC/Jacobian, represented residual and existing GMRES direction
pipeline. Only a genuine transient C/L relative storage-law comparison
failure with positive finite scale, nonzero represented residual center
and remaining accepted-iteration allowance may trigger one full
damping-1 correction. Zero RHS, hard physical/arithmetic/ledger/sample
faults, insufficient work, failed merit or absolute tolerance, or a
failed second physical audit remain typed refusals. No backtracking or
hidden retry in the extra lane.

## Lower Rust API

- quote_native_mna_driven_physical_refinement_context_v1 and
  create_native_mna_driven_physical_refinement_context_v1 create the
  actual typed resource scope, an ordinary driven permit, and an
  explicit context-bound physical-refinement capability.
- Initial and preceding states use the existing strict direct driven
  methods with the genuine ordinary permit from this same context.
- accept_native_mna_driven_be_with_physical_refinement_v1 and
  accept_native_mna_driven_bdf2_with_physical_refinement_v1 take
  both permits. They use the shared controller, immutable authentic
  history/drive, and actual one-time source sample.
- The returned envelope contains the genuine accepted state/ordinary
  acceptance receipt plus optional actual first-failure witness and
  refinement evidence. First-pass adequate states do not enter an
  extra direction. A hard failure cannot publish a state or advance
  lineage.

The opt-in paid scans track residual centers during the existing
authorized row scan (21/45 rather than 20/44 credits per row); there is
no additional uncharged scan. The actual first failed physical audit is
recorded separately; a recoverable relative guard has one separately
priced eligibility action. The same original residual merit must
strictly descend, the new candidate must meet the original represented
absolute tolerance, and the complete unchanged physical audit must
pass before publication. The receipt reflects actual accepted/rejected
trial counts; a strict descent outside absolute tolerance is a rejection.
Cancellation or insufficient budget retains actual previous completed
receipts and sampled source authority, not fabricated success.
The old ordinary lane retains original role and tariff shape.

## Evidence

Independent debug and optimized V tests passed all four real direct
cases, with byte-identical raw report lines. Seven independent resource
groups passed in each profile, including the genuine first physical
failure/second audited state, exact paid prefix, foreign capability,
one-short work, cancellation, lineage and cleanup. The true t8 corrected
voltage/current words are 3feffffffffffffe and 3cb0000000000000. A
separate signed BE and equal-step BDF2 tiny-storage correction passed;
variable-step BDF2 zero-center refusal remained genuine. All four
direct V tests also passed with a 2 MiB debug / 1 MiB optimized test
thread stack. This is a tested boundary for these four cases, not a
general stack guarantee.

A total of 102 inherited independent resource cases passed in the
debug regression; earlier raw numerical reports and typed role
vectors compare byte-identical. The existing public RC and real
incomplete strict CLI records also compare byte-identical at the
same input/options/caps, including the original refusal status.
The existing standalone HTML/WASM artifacts (both ordinary
workbench and recorded viewer) remain byte-identical to the
previous checkpoint; actual Node offline regression passed.

Clean Linux: default 1,216 tests passed / 0 failed / 37 ignored;
expanded 1,254 tests passed / 0 failed / 37 ignored. Strict fmt and
default/no-default/expanded Clippy passed; 49 numerical acceptance
cases passed. The six public regression tests are integrated into
the ordinary and expanded gates. [Standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52873565435) and [all 30 opt-in jobs](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52873565425) completed successfully on code commit 6f1d21f.

The near-zero example tests a genuinely representable defect; it does
not imply that all near-cancellation cases have representable solutions.
Variable-step BDF2 with exact center-zero but nonzero outward storage
enclosure retains its true typed refusal. No blanket convergence or
same-device MATLAB performance claim is made. This direct API is not yet
used by the CLI or file viewer; recorded old strict failure remains
intentionally unchanged. The following milestone can adopt the same
verified gate in the schedule/host without duplicating numerical code.

## 中文说明

原先真实 RC 第 8 步中，普通绝对容差允许了接近零的小误差，但严格
储能方程拒绝，实际电压/支路电流的精确解本来能被 binary64 表示。
本阶段把这一类真实失败接入同一个原生 MNA 控制器：明确启用后，仅
在实际 C/L 相对储能方程失败、真实残差非零且迭代预算允许时做一次
全步长额外修正。原始方程审核、严格下降、绝对容差和完整物理审核
均不放宽；真正零残差、不能代表的局部条件及其他硬错误仍拒绝。

先用原有严格方法生成真实历史，显式能力与旧驱动许可绑定同一上下文。
新版独立记录首个真实失败、资源工作和最终实际接受/拒绝；历史、
源样本、资源所有者和谱系保持可审计。当前只是直接底层 BE/BDF2
接口，不改变 CLI、文件协议、既有失败记录或浏览器查看器。
