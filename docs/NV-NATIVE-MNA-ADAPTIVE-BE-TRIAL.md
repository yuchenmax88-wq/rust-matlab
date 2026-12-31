# Native driven backward-Euler step-doubling trial (N3a)

The Rust host now has one dedicated adaptive trial primitive over the same
native MNA driven BE acceptance transaction. It is not an additional solver,
not a fixed schedule called adaptive, and not an adaptive CLI. This stage
provides a conservative error indicator for the represented discrete states;
it does not certify continuum truncation error, global ODE accuracy, or
universal nonlinear convergence.

## API and invariants

`quote_native_mna_adaptive_be_context_v1` and
`create_native_mna_adaptive_be_context_v1` provide a dedicated context/permit.
The permit exposes `driven_mut()` for the genuine existing Initial acceptance.
`JobBudgetV1::trial_native_mna_adaptive_be_v1` accepts that immutable prior
state, bound source/structure/drive program, explicit target time, original
nonlinear and GMRES policies, and positive A/V absolute and nonnegative
relative tolerances. It checks the same authentic context, lineage, history
and program before paid work. A finite increasing target must afford two
strictly increasing equal represented half-step differences whose exact
double equals the represented full h. An unrepresentable split is a typed
refusal, not an approximate midpoint masquerading as a valid grid.

Three ordinary driven BE transactions use the actual prior values as the
predictor for the coarse and midpoint states, then actual midpoint values
as the fine predictor. Each runs the existing nonlinear solver, drive
sampling, and physical acceptance checks. The compact receipt records actual
lineage, owner, time, nonlinear counts, source samples, and physical balance
for each completed step. No predicted future value or analytic replacement
is used. An accepted outcome transfers actual adjacent midpoint and final
state tokens. A rejected trial returns no state; a lower refusal retains the
completed prefix and typed cause. Prior immutable state is unchanged. Scratch
states are destroyed, never published or merged into a fictitious history.

For every actual coarse/fine coordinate, a rigorous upper bound on the
represented difference is compared with a lower bound on
`atol(unit) + rtol*max(abs(coarse),abs(fine))`. Node potentials use V and
branch currents A. The greatest exact ratio of represented bounds is selected
without a floating quotient; the first tie is retained. Nonfinite or
unrepresentable arithmetic is refused. Conservative rounding can reject an
otherwise adequate estimate; it cannot silently turn a failed bound into a
pass. Acceptance requires every coordinate to meet the bound.

Preflight authorizes 64 work credits. The comparison has a real `64*N`
barrier and 64 authorized credits per actual paid coordinate, with a
cancellation check before data access. On acceptance only, publication costs
64, is sealed, then checks cancellation before transferring the tokens.
Lower charges and lineage consumption are not refunded. No coordinate
vector is allocated by the wrapper. Dedicated metadata quote includes the
actual authentication, preflight, lower calls, retained tokens, receipts,
active meter and cancellation/error cleanup roles. Fixed-step entrypoints
and existing output schemas are unchanged.

## Independent validation

The independent numerical preregistration includes Fraction/Decimal
analytical references for RC, RL, RCL and nonlinear diode-RC. A follow-up
independent full binary64 dyadic lattice reproduces each outward bound and
exact worst-ratio comparison; exact equality/next representable refusal and
mixed unit/tie/sign checks are included. The original RC/RL inputs reach a
fine-step ideal zero storage rate. On actual Linux debug runs the strict
lower StorageLaw refuses the represented fine state; the wrapper exposes the
same Fine refusal, genuine coarse/midpoint prefix, zero comparison or
publication, and releases the scratch tokens. This remains a real limitation
of the lower physical solve, not a successful trajectory or an invitation
to weaken tolerance. Additional independent analytical offset cases have
nonzero local storage rates and complete, along with RCL and diode-RC.

Independent actual resource tests compare against three manual lower calls,
verify genuine owner/predictor lineage and the additional work, one-short
budgets, foreign context/program/time/policy rejection, real paid coordinate
and publication cancellation, exact metadata quote and release. On Linux
debug: 8 numerical test groups and 3 public resource groups passed, plus
one private group on the default test-thread stack. The separately run
connected equilibrium case has 100,000 nodes, 399,999 devices, 200,000
unknowns and actually compared all 200,000 coordinates, one full and two
half states. Work 1,274,813,626; logical resident peak 69,599,872 bytes;
worst difference zero. It demonstrates the shared estimator at scale, not
a general nonlinear performance or MATLAB comparison claim.

## Next

Use this exact trial primitive for a genuine bounded adaptive rolling
controller and output committed states, subject to minimum/maximum step,
progress and typed retry limits. BDF2 adaptivity, event localization and
adaptive CLI integration remain separate implementation and verification
work. No universal performance claim.

## 中文说明

N3a 接入同一套原生 MNA 驱动后向欧拉求解及物理审核，实现真实一步全步与
两次半步比较。只使用前一已认证状态和真实中间状态作为预测值。接受时仅返回
两份真实相邻历史；拒绝或失败则释放临时状态，不修改原输入。按实际 V/A
未知量，以严格有向误差上界与阈值下界比较，使用精确比值确定最差坐标。
64 预检、每实际坐标 64、成功时 64 发布的独立授权与取消有完整账目。
原固定步长接口及格式不变。原测试 RC/RL 理想零储能率导致真实下层严格拒绝，
保持拒绝；额外非零储能率 RC/RL、RCL、非线性二极管 RC 实测通过。真实连通
十万节点、399999 器件、二十万未知量的平衡工况逐项比较通过，不等同于一般
非线性收敛、连续时间误差认证或 MATLAB 速度优势。下一阶段是真正自适应
滚动控制器，并非目前已实现自适应 CLI。

### Optimized local result

The optimized independent tests also passed 8 numerical groups and 3
resource groups. The 100,000-node equilibrium separately ran in 0.83 s on the final source (0.74 s before lint-only changes)
on the cloud machine, with the same actual work, logical peak and exact
worst witness as Debug. This single local equilibrium measurement is not
representative of nonlinear solver performance or a MATLAB benchmark.
The Linux CI gate executes optimized independent tests, the explicit
large-scale case, and the previously frozen actual 80 fixed-wire digest
regression; its remote result remains pending until verified.

The final local source passed 1,285 default and 1,323 expanded tests with
zero failures; 44 explicitly ignored tests include the new scale test run
separately as above. Strict format checks and Clippy (default, no-default,
and expanded), all 49 acceptance checks, actual offline WASM/Node, and
CLI smoke checks passed. Actual final optimized CLI SHA-256:
`3d2c0b43b8e4a3455af83e9559e9fc17a5f978b1ed705750c1c16918d242f26f`.
The independent R replay against that executable verified 80 actual old
fixed-wire lanes byte-for-byte, including output status and stderr, raw
work, payload and peak fields. The published digest manifest and separate
CI replay are from the actual frozen parent data, not reconstructed output.
