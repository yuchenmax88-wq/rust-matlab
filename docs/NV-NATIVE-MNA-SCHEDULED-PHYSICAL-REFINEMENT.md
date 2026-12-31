# Native rolling and scheduled physical refinement (N2d5b)

The direct N2d5a bounded physical-equation refinement now has an explicit
native rolling and scheduled interface. The old strict Initial and
ordinary trajectory/schedule interfaces retain their behavior. No
numerical solver, data layout, physical law, tolerance, CLI or recorded
schema is changed.

The caller creates an actual driven trajectory or scheduled refinement
context (quote/create_native_mna_driven_trajectory_physical_refinement_context_v1
and quote/create_native_mna_driven_scheduled_physical_refinement_context_v1),
obtaining the existing ordinary permit and one genuine same-context
physical-refinement capability. Existing Initial/start/plan bindings use
the same ordinary permit. The explicit
advance_native_mna_driven_trajectory_with_physical_refinement_v1 and
pull_native_mna_driven_scheduled_trajectory_with_physical_refinement_v1
perform the actual one existing lower opt-in or strict step; they do not
introduce another solver or choose a hidden predictor.

The scheduled pull authenticates the actual capability before reading
or issuing a selector, including authentic Finished. A sealed selection
has one actual selector payment and one lower dispatch, with exact prior
history/source/sample. A lower repair takes place inside that dispatch;
no second source sample or plan selection. A finished poll has no new
paid numerical work. Failed attempts preserve the real current/older
states and cursor ordinal; typed errors contain the actual selector and
lower failure prefix, and the caller can retry the same endpoint. The
caller receives a genuinely retired older state only after an actual
successful commit. Aliased history pins share one real owner/pin slot,
with lifetime accounting distinct from logical lineage.

## Actual engineering evidence

The public synthetic RC circuit previously stopped at target ordinal 8
under the ordinary strict path. The same real authored 18-target
continuous rolling and scheduled exercises now accept all eighteen
states using explicit refinement, no relaxed physical tolerance. An
independent exact Fraction oracle recomputed all seventeen actual BE
steps from the genuine previous raw binary64 states and authored source
inputs. Direct/scheduled results and optimized/debug report words are
identical. Fixed and variable BDF2 controls retain actual success or
genuine zero-center refusal, with no fabricated accepted history.

The independent optimized scale exercises use a *connected* one-dimensional
chain of 100,000 electrical nodes, 399,999 actual R/C/I and chain
components, 200,000 unknowns and 599,998 actual sparse CSC entries.
Two fresh equilibrium runs (direct and scheduled) accept five real
states each: strict Initial and four BE/BDF2 steps at 0, 0.5, 1, 1.5,
2 seconds. Every actual node/branch value is checked at each accepted
equilibrium (1 V, 0 A), together with actual source and resistor
100,000 W, stored 50,000 J, real interpolated samples and exact final
knot, and no refinement evidence. The direct and scheduled actual
accounted resident peaks were 69,599,872 and 69,599,952 bytes,
respectively. The 80-byte difference is the actual plan storage, not
a parallel solution. The native logical resource ledger is not OS RSS.

The separate large near-stationary scheduled BE attempt uses actual
authored R=C=1 grounded plus chain components, authentic strict initial
p=1-2^-51, source current 1 A at target, and explicit caller approximate
predictor [V=1-2^-52, i=2^-51] at every node/branch. It really entered
one strict typed storage-law failure, same original correction pipeline,
and one actual extra full step; it did **accept** the corrected
200,000-unknown state with full unchanged physical audit. Independent
checks visit every actual scalar and each chain adjacency; do not infer
bit-identical per-scalar records from summary output. The actual maximum
KCL and storage relative errors are 0 and local storage defect is 0;
the genuine common energy balance is about -2.22e-11 J, within the
original 2.85e-9 J allowance. Actual ledger-accounted peak 120,809,416
bytes, work 3,762,421,579 credits. This is true large sparse near-zero
correction, not evidence of arbitrary nonlinear transient convergence
or a MATLAB performance comparison. Explicit caller context budgets
were 1 GiB resident, 512 MiB payload, 100 billion work credits; this is
a caller resource policy, not a hard model dimension limit.

The public optimized-scale follow-up reconciled genuine nested receipts
against both context and job work deltas. Direct Initial and four
steps paid [269904415, 346701006, 474703846, 346701006, 423503846];
scheduled steps are exactly +16 each (the actual selector). The
near-zero scheduled Initial and accepted repair paid 269904431 and
3436910977, respectively. All three cases ended with zero actual
committed/pending bytes, live owners, pin slots, reservations and
reserved disk; the real job and its one worker remained, and spent
work/payload/peak counters did not reset. These are actual measured
ledger values, not an inferred capacity guarantee.

The independent debug/optimized small V3 and resource R7 each passed,
with all 37 raw scalar/receipt report lines and the typed resource
vectors byte-identical across profiles. All three small tests also
passed on actual 2 MiB debug and 1 MiB optimized test threads.
The three public scale cases passed on ordinary optimized test thread
stack; the new Linux CI scale step explicitly invokes them on
publication rather than silently omitting them. An inherited 109-resource-test debug regression
passed with exact prior raw numeric reports and typed role vectors.

Actual clean Linux default tests passed 1,221 / 0 failed / 40
explicitly ignored, with the three actual scale tests separately
executed in optimized mode. Strict formatting and default/no-default
Clippy passed, 49 numerical acceptance cases passed. Actual native
release and old ordinary V2 binary/text records (including the
true strict failure prefix) were verified; both previous standalone
HTML/WASM products remained byte-identical and real Node regressions
passed. Expanded 1,259 tests passed / 0 failed / 40 explicitly ignored;
strict expanded Clippy also passed. GitHub CI reruns on the new
checkpoint including the explicit Linux optimized scale invocation.

## 中文说明

修正不再仅限一个直接步进接口，已接入真实滚动双历史和不可变时间计划。
旧严格初始/普通路径保留，不另外设求解器、不重复采样，也不放宽容差。
每次计划选择和下层求解只发生一次，真实失败保留同一序号和历史可重试；
成功后返回实际被替换的历史，释放由调用方所有权决定。

原先在第8步严格拒绝的真实RC案例，显式修正后的直接/调度两条路径均
实际完成18个状态。十万连通电气节点、二十万未知量、399999个元件的
真实平衡工况各5步通过；另一个真实近零储能错误也确实修正，并通过完整
原物理审核，而不是用放宽精度换通过。近零案例引擎资源账目峰值约
120.81 MB，实际KCL与储能相对误差为0，能量差在原许可范围内。
这不是进程RSS、MATLAB速度对拍或任意超大型动态仿真的通用保证。
