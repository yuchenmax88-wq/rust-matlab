# Actual next-drive-knot alignment for the adaptive controller (N3c)

The native adaptive controller now limits its target to the next authored
PWL drive time, or the requested end when earlier. A step-doubling estimator
can otherwise sample an endpoint and midpoint on either side of an interior
kink, see no forcing change, and incorrectly appear adequate for that
represented discrete trajectory. N3c changes the existing controller by
default; no legacy rolling path or alternate solver is introduced.

## Shared lookup and receipt

`JobBudgetV1::next_native_mna_drive_knot_v1` borrows the genuine existing
`NativeMnaDrivePwlPermitV1`, program, current represented time and cancellation.
After actual source/job/context/pin authentication, it reuses the existing
time validation and paid binary search. A direct query returns the genuine
program descriptor, query time bits, Exact/Interior relation, real lower
knot index/time and optional true successor, number of actual visits,
whether a distinct real successor read occurred, and actual work receipts.
It never reads a drive amplitude row, interpolates, allocates a numeric
owner, copies the time table, or scans the full table.

For an exact hit the immediately following authored knot can be reused only
when it is the actual already-read binary-search upper neighbor. Otherwise
one separate paid read obtains the actual successor word. An interior miss
uses its genuine paid bracket; exact final hit returns no successor, while
an exterior miss is a typed refusal. The final paid validation checks
strictly increasing time and actual indices/extent. Signed zero raw bits
from the authored knot are retained even when serving a numeric equal
query. The existing paid time phase costs64, each actual search read8,
one additional uncached successor read8 if needed, and final validation8.
The existing lookup ceiling `8*bitlen(knot_count)+16` accommodates the
real work. Actual prepay, authorization, unused credits and actions remain
explicit. The shared meter checks cancellation immediately after an actual
BeforeData hook and after the actual AfterSeal hook before returning a
result. Ordinary existing successful sample output and prices are unchanged.

## Controller integration

An authentic terminal cursor returns the previous terminal outcome, no
action. Ready obtains the actual next-knot receipt using the same PWL
permit before Plan64; lookup failure produces nested typed Drive error and
actual prefix, no grid, no trial, no attempt count increment. Plan computes
`cap = min(requested_end, next_authored_knot)` using the authored raw knot
on numeric equality. A paid candidate must be finite and strictly greater
than current time, no greater than cap, within actual represented minimum
and maximum step, and strictly smaller than the previous rejected step when
retrying. All nominal/neighbor checks use the same genuine N3a equal-half
geometry. The controller cannot jump over a knot even by choosing a one-ULP
larger neighbor. A cap closer than the user minimum produces typed MinStep;
a one-ULP/otherwise impossible grid is typed UnrepresentableGrid. No waived
min step, artificial midpoint or fake completed endpoint. Actual legal
subnormal grid may still be genuinely refused by the shared lower solver.

One actual N3a trial at most per advance, same strict physical and nonlinear
solver, same atomic actual adjacent state transfer and independent paid
decision, no lower retry or alternate solver. The controller stores the
authentic lookup receipt and cap word in its actual prefix. Old fixed native
commands and explicit target N3a direct trial continue to provide their
previous semantics, including explicit target selection and raw output.
No adaptive CLI or general dynamic event localization yet.

## Independent actual pulse comparison

Consider a parallel V/R/L circuit R=L=1 with iL(0)=1 and real PWL knot
words at t=[0,.5,1,2], V=[1,5,1,1]. The independent discrete Fraction
reference is not used to predict future states. An actual direct N3a trial
with H=2 samples the endpoint and midpoint at V=1 and its represented
step-doubling estimate is exactly zero; it returns [1,-4,3], missing the
interior pulse. The now-default controller clips actual target times to
.5,1,1.5,2 and yields the independently derived [1,-6,5]. It thus no longer
skips that authored excitation. This is a real discrete comparison, not
a certified continuum error or universal convergence claim.

Actual independent tests also verify end before or at a knot, interior
initial time, mild real diode circuit, authored signed-zero endpoint,
strict minimum and ULP/subnormal boundaries, exact/interior/last/exterior
queries, a 100,000 authored-knot table with logarithmic actual paid reads,
and old connected 100,000-node controller and direct trial regressions.
Independent resource tests verify actual cached and uncached reads against
same authentic permit, exact prepay/authorized/action counts, global
one-short, partial cancellation at actual reads/seal and no owner growth.
The prior N3b rolling resource test now includes the required real next-knot
receipt/fees; no old legacy behavior is retained merely to satisfy a test.

## 中文说明

N3c 修复了自适应试算可能跨越短脉冲和斜率突变节点的问题：默认限制目标不得超过
真实驱动的下一个时间节点，或者更早的用户终点。复用已认证的 PWL 二分查找和实际
按次读取计费，不复制整张时间表、不读取幅值、不增加数值所有者。严格保留真实前序
状态、最小/最大步长和可表示二等分检查，不能合法推进就明确停止，不跨节点或降低
约束。独立实测中，原显式 H=2 的真实试算估计为零却漏过了 t=.5 短脉冲，最终
[1,-4,3]；新默认对齐 .5、1、1.5、2，得到独立 Fraction 参考 [1,-6,5]。
它仍是离散求解指标，不宣称连续时间误差、通用非线性收敛或 MATLAB 性能优势。
下一步接入实际自适应轨迹事务和用户 CLI。

## Actual local verification

Debug and optimized independent public V passed 12 numerical groups, one
new direct resource group and five updated controller resource groups; the
existing nine N3b and eight N3a public numerical regression groups also
passed optimized. Four new and migrated private cancellation groups passed
on the ordinary Debug thread stack. Separately, two real authored 100,000
knot queries (numerical and resource checks) passed Debug and optimized:
observed binary visits at most17, actual authorized lookup at most144 after
the distinct final metadata action, including the real uncached successor
case. No extra owner or amplitude-row read.

The real connected 100,000-node, 200,000-coordinate repeated adaptive
controller passed both profiles: total work spent (including prepayment) as recorded
by the ledger 2,327,117,540, logical peak69,599,872 bytes; 192 more credits
than the old controller for two actual next-knot queries, no extra peak.
The explicit direct N3a large trial preserved exact prior work1,274,813,626
and peak69,599,872. These are evidence of the actual shared computation, not
MATLAB comparative speed or arbitrary-scale nonlinear convergence.

Final local default **1,316** and expanded **1,354** tests passed with zero
failures; 47 explicitly ignored (the four relevant scale regressions were
run separately). Strict format and Clippy default/no-default/expanded,
49 actual acceptance checks, offline WASM/Node and CLI smoke checks passed.
Final optimized CLI SHA-256:
`689cf361e3eb621174a7d3cecd34e3a52c79ea3cd8ff05bbb143ac5f4bf787fa`.
The independent R replay of 80 actual fixed-wire parent lanes matched every
byte, status and stderr, including real work/payload/peak fields. The genuine
next-knot numerical/resource and 100,000-knot gates are added to Linux CI;
current remote results are only claimed after verification.
