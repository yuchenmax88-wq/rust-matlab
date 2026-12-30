# Authenticated native MNA authored drive program (N2a)

[English](#contract) · [简体中文](#中文说明) · [Accepted-state BDF2](NV-NATIVE-MNA-BDF2-ACCEPTANCE.md) · [Piecewise-linear sampling (N2b)](NV-NATIVE-MNA-DRIVE-PWL.md)

## Contract

`JobBudgetV1::bind_native_mna_drive_program_v1` binds actual authenticated
packed MNA structure and three immutable ledger pins: ordered zero-based
independent source record ordinals, strictly increasing finite authored time
knots, and finite F64 values in knot-major contiguous rows. Selected ordinal
must be a genuine authored independent voltage or current source (tag 1/2).
Both source count and clock length are nonzero; table length is exactly checked
source_count × knot_count with host-representability checks, no fixed engineering
count cap. One knot and arbitrary nonuniform grids are valid. Values represent
volts or amperes according to the actual selected authored record. The program
is noncloneable, privately tied to actual context/job, source/structure owner
generations and all three live carrier pins. Separate valid bindings of equal
content on different structures keep distinct actual provenance. Public receipt
or copied descriptor cannot reconstruct authority. The authored scalar values
and symbolic structure are not modified.

`sample_native_mna_drive_program_v1` reauthenticates the actual bound program,
validates finite raw target time and performs deterministic binary equality
lookup on the actual immutable clock. Exact numerical equality accepts signed
zero equivalence while recording both raw target and authored knot bit patterns.
A successful lookup exposes the actual borrowed, contiguous source row and
actual ordinal slice, with no numerical copy, new buffer, owner or pin. The
same owner can hold clock and table when the shape is valid; distinct capacities
are deduplicated by genuine ownership. Missing knots (including outside the
authored domain) are explicit typed refusals, not interpolation, extrapolation or
implicit hold. This is a reusable **diagnostic data provider**, not yet integrated
into time advancement or nonlinear solve. The existing Initial, BE and BDF2
routes remain unchanged.

## Resource and failure evidence

Actual metadata work64 authorizes shape/range/descriptor validation after pin
authentication, then the actual scan ceiling is `16d+8k+dk` credits for d source
ordinals, k knots and the d×k table: 16 per actual ordinal, 8 per actual time,
value scan chunks of up to 256 at their actual count. A genuine full work-floor
barrier precedes the scan and the actual scan ends with a genuine seal. Sample
uses a separate actual64 target validation, then actual deterministic search
8 per visited midpoint and16 for the actual checked row range and borrow,
bounded by `8*bit_length(k)+16`, no unused data scanned. Each pool's actual
whole-action refill and seal are visible. Typed failures record the exact
phase, operand/code/index/raw word as appropriate and actual sealed/partial
work. Old nonfinite F64 ingress genuinely refuses before creating a retained pin;
its existing attempted allocation/paid work and payload are not denied or
rewritten by this provider.

Actual measured typed metadata roles max 3,560 bytes on x64, within the existing
8,192-byte generic shell with no uplift. All payloads are existing true ledger
owners; borrowing is not a second numeric allocation or pin. Credits are
logical bounded actions, not wall-clock performance.

## Verification

Independent debug and optimized (O3) V: 24 bind cases (5 valid, 19 typed refusals), 37 sample
controls (23 exact raw, 14 typed refusals), genuine authority and ingress
controls, exact source ordinal/row words including signed-zero/subnormal/large
finite values and nonuniform 129-knot grid. Independent R actual debug/O3 resource
controls (including true capacity dedup, actual visited midpoint actions,
cancellation, real competing jobs, exact one-short budgets, no allocation)
pass; old authenticated Initial/BE/BDF2 capture 6 V and 57 R raw lines
byte-identical to the pre-change parent. Real 100,000 selected sources with
300,000 table words exercise an actual structure and borrowed row; independent
scan paid/auth 1,900,024 credits and sample total96 for the tested lookup.

Public reproduction:

```sh
cargo test --locked --offline --test native_mna_drive_public_v -- --nocapture
cargo test --locked --offline --test native_mna_drive_public_v -- --ignored --exact public_drive_100k_sources_three_knots --nocapture
```

Actual 100,000 selected current-source records and 300,000 authored values
in three rows, genuine actual source/structure and immutable borrowed row
start 200,000 with exact owner/pointer correspondence. This demonstrates
scalable drive data and zero-copy sampling within the admitted hardware
resources, not integrated driven simulation, arbitrary time interpolation,
continuous-time power accuracy or comparative performance.

Linux full default 1,189 and expanded 1,227 tests passed (zero failures,
31 explicitly ignored; the new 100,000-source diagnostic was independently
run). Strict formatting and three Clippy configurations passed, 49/49
independent numerical acceptance tasks passed, optimized CLI and offline
WASM/Node passed (17 FFT vectors, 8,074 bitwise components, zero network).
The portable Windows source roster includes the new production module.
Exact N2a [standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52788474639) and [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52788474728) passed.

## 中文说明

N2a 首先建立统一时变独立电压/电流源的真实数据底座：认证实际源与结构、
三个真实不可变pin（严格有序选择记录、有限严格递增时间、按时间行连续的
有限F64幅值表），只选择真实独立V/I记录；电压/电流单位由实际记录决定。
时间和源数量不设固定工程上限，维度乘积及实际硬件资源准入严格检验。
程序与样本不能由普通收据伪造。真正重新编译的相同内容结构绑定后形成
不同身份；实际外来上下文或任务拒绝。

精确结点按实际二分访问，每次返回原表真实借用行与真实记录序号，零数值
复制、零新分配、零额外pin；有符号零数值等价但保存原始位。未命中明确
拒绝，不假装插值、外推或保持。元数据64真实计费，扫描16d+8k+dk、实际
最后块计费；采样目标64、每访问中点8、真实行16，收据及阶段错误保留实际
计费。实际专用角色最大3560字节，普通8192元数据壳不变。

调试和优化构建均通过独立绑定24例、采样37例及真实身份/入口验证通过；实际100000路选定
电流源、300000幅值、第三行从200000起点的原表借用实测，真实所有者与
指针一致、无新数值分配。原Initial/BE/BDF2的63行原始结果完全一致。
此次只完成统一数据采样提供器；下一步用同一提供器实现分段线性采样，
再将其接入真实时间驱动的同一个求解和物理审计内核，不另造求解器。

Linux完整默认1189项、扩展1227项通过，0失败、31明确忽略（新增10万源独立实跑）；严格格式、三配置Clippy、49/49独立验收、优化CLI及离线WASM/Node（FFT17组、8074个位级分量、零网络）通过。Windows源码清单已补齐，N2a [标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52788474639)、[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52788474728)通过。
