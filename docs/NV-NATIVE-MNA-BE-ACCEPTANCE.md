# Genuine native MNA Backward Euler accepted-state continuation (N1d1b)

[English](#contract) · [简体中文](#中文说明) · [Initial accepted state](NV-NATIVE-MNA-ACCEPTED-STATE.md)

## Contract

`JobBudgetV1::accept_native_mna_be_v1` accepts the genuine transient permit,
authenticated source structure, genuine guess, immutable previously accepted state,
explicit target time, and existing nonlinear/GMRES policies and cancellation flag.
It shares exactly one acceptance transaction with Initial, the same evaluated
F/J provider, nonlinear controller and authored R/V/I/C/L physical audit. There is
no second integrator, no raw history or caller-provided step override.

An actual predecessor must belong to the same originating job and context and
match the authenticated source, actual structure and branch-kind owner generations.
Recompiling equal content does not confer state authority. A finite target must
strictly exceed the actual sealed prior time. The represented binary64 difference
is computed once, must be finite and positive, and the existing coefficient
provider independently governs representability (including reciprocal failure).
The new state records exact target and step words, consecutive step number,
predecessor lineage and actual candidate owner. As in Initial, only actual represented
tolerance and strict physical audit together permit state publication. BE verifies
actual endpoint power, integrated work, stored-energy change and numerical damping;
no claim of continuous-time exactness or a general DAE error guarantee.

Immutable branches are deliberate: two genuine children can share a parent,
time or numeric owner and still have distinct accepted lineage IDs. History is the
actual borrowed immutable parent pin; alias with the guess deduplicates input
ownership. A satisfactory guess is authentically repinned, a corrected candidate
moves its genuine owner. The child owns its pin, not a borrow of the parent; the
parent may be dropped after acceptance. Cancellation or refusal preserves the
previous state, does not expose a partial child and does not consume lineage.

## Resources and failure evidence

The two separate real bounded 64-credit wrapper pools remain, with publication
paid only after actual physical success and repin/move. The existing BE coefficient
pool authorizes 8 credits per actual evaluation, including each genuine nonlinear
trial; no duplicate coefficient arithmetic or meter. The shared physical audit
charges (16+320)d+3p+1 for authored device count d and node count p, with actual
whole-action refill and temporary roles. A retained predecessor is an already-live
pin, not an additional owner or hidden numerical array. On the measured x64 build,
the dedicated actual transient metadata maximum role is 16,000 bytes, old nonlinear
11,080 bytes and generic 8,192 bytes unchanged. These are host roles, not model
size limits. Errors retain actual sealed/partial work and real lower causes.

## Verification

Independent debug and optimized (O3) V: 15 frozen numeric/refusal cases (7 accepted, 8 refused),
plus actual context/job/recompiled-source authentication and genuine alias sibling
lineage / parent-drop exercises. Includes exact RC/LC endpoints, nontrivial
eight-node corrected case with genuine accepted C/I histories, large-epoch step,
signed-zero/equal/earlier target refusals, overflow and lower reciprocal refusal.
Independent debug and optimized (O3) R: eight groups cover precise resource admission, work/slot
competition, actual previous history pointers, coefficient and physical work,
repin/move/branch ownership, cancellation and rollback. Prior Initial 10 V and
21 R raw lines match authentic pre-change baseline exactly.

Public reproduction:

```sh
cargo test --locked --offline --test native_mna_be_acceptance_public_v -- --nocapture
cargo test --locked --offline --test native_mna_be_acceptance_public_v -- --ignored --exact public_be_acceptance_connected_100k_rc --nocapture
```

The synthetic actual connected RC network starts with a genuine accepted Initial
state, then advances BE from that authenticated history, aliasing `initial.values()`
and keeping the accepted child independently alive. 100,000 nodes, 200,000 unknowns,
299,999 device records, exact endpoint source/resistor power 99,999 W and stored
energy 125,000 J; lineage 2, tracked peak 62,399,856 bytes, accepted step work
224,906,414 credits. Debug and O3 raw scale records match. This is a scoped equilibrium step, not arbitrary nonlinear
large transient convergence, adaptive stepping, BDF2 acceptance or a performance
comparison with MATLAB.

Full Linux gates: default 1,186 and expanded 1,224 passed, zero failed,
29 ignored; strict format and Clippy default/no-default/four-feature union,
49/49 numerical acceptance, actual optimized release CLI and offline WASM/Node
(17 FFT vectors, 8,074 bitwise components, zero network). [Standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52777523030) and [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52777523147) passed.

## 中文说明

N1d1b 接入真实已接受状态的后向欧拉时间推进。Previous 必须是同一真实
资源上下文、任务、来源与结构所有者世代的不可变状态；相同内容但重新
编译的结构不构成原历史。由有限且严格递增的目标时间一次计算二进制
步长，复用共享系数评价、非线性终态、真实物理能量审计，不另造求解器，
不接受任意历史或手填步长。保存时间、步长、连续步号、真实前驱谱系和
候选所有者。严格物理不通过，即使表示残差容差宽松也不发布；取消或拒绝
保持原状态且不消耗谱系。

允许同一父状态形成真实不同子谱系；同一数值所有者不等于同一谱系。历史
实际借用，猜测别名去重，合格值重用真实 pin、修正值转移所有权。子状态
返回后可释放父状态。时间与发布各真实计费64、实际 BE 系数8，严格资源
门禁及实测专用元数据壳16000字节，普通与非线性专用壳不变。

调试与优化构建均通过独立数值15例（7接受、8拒绝）及真实认证、分支、历史别名验证通过；资源
8组、旧Initial31条原始对照完全一致。实际连通10万节点、20万未知量、
299,999器件的RC平衡状态从真实 Initial 推进到 BE，功率99,999 W、储能
125,000 J、谱系2、跟踪峰值62,399,856字节。非任意大规模动态收敛、
自适应、BDF2或MATLAB性能的承诺。Linux全量门禁默认1186、扩展1224项通过，0失败、29忽略；严格格式、三配置Clippy、49/49数值验收、优化CLI及实际离线WASM/Node（FFT17、8074位级对照、零网络）通过。[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52777523030)和[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52777523147)均通过。下一阶段再认证前驱的真实前驱，接入
BDF2双历史，继续坚持单一统一求解内核。
