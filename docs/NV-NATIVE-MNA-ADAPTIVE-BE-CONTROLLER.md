# Native driven adaptive BE rolling controller (N3b)

N3b turns the N3a three-step estimator into a genuine resumable adaptive
trajectory. Each advance executes **at most one actual N3a trial**: one
coarse backward-Euler step and two adjacent half steps, via the same shared
MNA nonlinear solver and strict physical audit. The host can advance again
immediately. There is no hidden solve retry, alternative solver, or fixed
schedule presented as an adaptive one. This is a discrete error indicator,
not a certified continuum or global ODE error bound.

## Host contract

The dedicated `quote/create_native_mna_adaptive_be_controller_context_v1`
provides a controller permit with `adaptive_mut()` for existing native
initialization. `JobBudgetV1::begin_native_mna_adaptive_be_controller_v1`
consumes an authentic driven state only on success, otherwise returns the
same token with typed error and resource evidence. The opaque cursor holds
the actual current state and optional adjacent midpoint, finite positive
minimum, initial and maximum step, exact finite increasing end within the
bound drive program, per-unit absolute/relative tolerance, solver policies,
and user-specified total attempt and consecutive rejection limits. It
exposes immutable current/older/status/counters/next step and allows extraction
of the true adjacent pair. There is no extra coordinate storage or fixed
engineering dimension ceiling introduced here.

Each advance authenticates context, job, source, structure and drive program
against the actual current token. Terminal cursors do not issue work or
fabricate completion. The paid plan chooses a nominal represented target
from the current time and proposed h/end. Up to three distinct finite
nominal/neighbor candidate grid checks can be paid, with explicit evidence.
A candidate must be strictly inside the remaining progression, obey actual
represented h limits, and use the same exact N3a equal-half geometry. After
an estimator rejection the next actual h must be strictly smaller. No min
waiver for a final short remainder, no invalid one-ULP interval, no fake end.

One actual N3a trial follows. Only its genuine estimator rejection chooses
half of actual h, clamped to minimum, and retains the current pair and time.
When the estimate meets the threshold, exact comparison of the represented
worst ratio to 1/4 decides doubling (clamped without overflow) or keeping h.
The actual midpoint and fine final state become the adjacent old/current
pair only after the separately paid decision seals and cancellation is checked.
The old pair is dropped sequentially. Actual microstep indices advance by two;
macro acceptance by one. A successful lower trial that is cancelled before the
outer commit has a real private receipt, no published progress, and no new
retained owners. Five checked counters distinguish issued, completed, accepted,
rejected and consecutive rejects. Work and lineage cannot be refunded.

Genuine lower solver/source/physical/ledger/cancel failure is terminal with
the precise lower error; it is not silently downgraded to an estimator
rejection or a heuristic automatic retry. User minimum step, rejection and
attempt bounds and inability to represent a valid grid produce typed stops.
When a cursor is extracted, the two adjacent actual states can be used by
existing native BDF2. This does not make the controller adaptive BDF2.

Start128, Plan64, each actual eligible Grid32, and Decision64 are distinct
metered actions. No charge for a terminal no-op or skipped grid candidate.
Each lower N3a action is unchanged. Resources are checked before real work;
actual paid prefix and cancellation boundaries, metadata living roles for
old and private-new pairs, live meter and error cleanup are accounted for.
Raw fixed commands/wire and original N3a direct trial remain unchanged.

## Independent trajectory reference

A true parallel V/R/L circuit with R=L=1 and imposed V=1+4t until t=1,
then V=5+(t-1)/4, starting x=[1,-2,1], has exact discrete Fraction
references (no future guesses). With min1/8, max/initial1, atolA1/2,
atolV1/8 and relative0, actual initial h=1 is rejected, subsequent h=1/2
accepts t=.5,1,1.5; the smaller-slope accepted estimate grows h to1, accepts
2.5, then clips to actual end3. Actual final x=[5.5,-20.59375,15.09375]
exactly agrees with [11/2,-659/32,483/32]. The actual extracted adjacent
pair is tested with existing BDF2, not reconstructed. Further cases exercise
minimum, reject/attempt limits, genuine original zero-storage-rate lower
Fine StorageLaw terminal, one/two ULP endpoint checks and a connected
large equilibrium. No tolerance was relaxed; a true lower physical refusal
terminates the controller instead of being hidden by adaptation.

## Boundaries and next work

This is a direct Rust controller; adaptive CLI, streaming observations,
explicit PWL knot alignment and event localization are separate next steps.
Within a step the genuine drive uses existing N3a exact/interpolated samples;
there is no claim that unsampled interior knots are automatically found.
No arbitrary-grid guaranteed completion or same-hardware MATLAB speed claim.

## 中文说明

N3b 在同一套原生 MNA 后向欧拉求解和 N3a 全步/半步估计上实现真正可恢复的
滚动自适应控制器。一次推进最多一次真实试算，按明确估计拒绝才缩步；接受且
精确最差误差比不超过 1/4 才增步。目标终点、最小/最大步长、真实二等分时间网格、
尝试和拒绝上限均显式验证。成功后才交换真实相邻中间/终点状态，失败保留原双历史，
实际下层已耗费的工作与谱系编号不退还。真实下层物理拒绝仍终止，不放宽容差、不伪造
求解进度。独立 V/R/L 电路实际经历一次拒绝和五次接受，最终状态与 Fraction
解析离散参考完全一致；实际相邻历史能交给既有 BDF2。此阶段尚非自适应 CLI，
下一步接入真实驱动节点对齐与流式接受状态。

## Local verification

Independent actual Debug and optimized tests both passed nine numerical
and four public resource groups. Two private resource groups passed on the
ordinary Debug test-thread stack, including cancellation after a genuine
private successful third trial with an already-established older/current
pair. Both actual previous states were retained and the consumed three
lineages were not refunded. The explicit connected 100,000-node equilibrium
case actually checked 200,000 coordinates and progressed through repeated
controller attempts. The Debug and optimized runs agree on authorized work
2,327,117,348 and logical resident peak 69,599,872 bytes (optimized elapsed
1.30 s on the final source in this cloud machine (1.11 s before a test-only lint annotation)). This is a single genuine equilibrium scale
measurement, not general nonlinear performance.

Final local default **1,300** and expanded **1,338** tests passed, zero
failures; 45 explicitly ignored (the new connected scale was executed
separately). Actual strict format/Clippy default, no-default and expanded
checks, 49 numerical acceptance checks, offline WASM/Node and CLI gates
passed. The final optimized CLI SHA-256 is
`4c1da95ddd4a16d659f9ee81c13e54a3afbb1deec3804a66f655a57eadc0a7f2`.
The independent exact R replay of 80 actual fixed-wire parent lanes matched
all output bytes, status and stderr, including work/payload/peak fields.
The earlier N3a shared wire/regression gates remain in CI, with actual new
optimized controller and scale tests added.
