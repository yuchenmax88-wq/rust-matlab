# Native V3 zero-conductance drive diagnostics (N5b2a)

[English](#english) | [简体中文](#简体中文)

## English

The immutable actual native drive-program host API now offers explicit `JobBudgetV1::bind_native_mna_drive_program_v3` with the same source/structure, selected ordinals, knot times and authored values pins as the existing V2. It authenticates the genuine immutable device identities, ordinals, table shape and source owner generations, with literal descriptor schema3 even if every authored value is positive. V/I signed finite values are unchanged; G10 admits raw signed +0/-0 and finite positive conductance, with distinct typed NegativeConductance for negative nonzero. V1/V2 behavior and their wire/profile remain unchanged.

The existing streaming paid typed validation is reused (metadata64, 16 per actual selected ordinal, 8 per actual knot, 9 per actual typed cell, genuine bounded chunks up to256). Genuine exact knots borrow original raw row bytes; genuine interior PWL uses the same exact dyadic interpolation and actual allocated row. Both signed zeros preserve the established raw-bit policy: exact authored sign, identical signed zero endpoints retain that sign; distinct signed zeros at interior use the existing canonical positive-zero rule. A true positive result that cannot be represented without rounding to zero remains the existing typed Erasure refusal. No invented zero switch threshold, no implicit base parameter fallback.

**No new driven acceptance is introduced here.** Existing ordinary, refinement, adaptive, guard, timed, roster and Event authority paths use strict authenticated program binding. They reject any literal V3 program after authenticating its actual source and live pins, before sampling or paid lower work, including positive-only V3 on a positive base. The prior V1/V2 accepted path remains available subject to original source limits.

The existing private diagnostic endpoint can read genuine V3 exact/allocated samples, and the same shared actual MNA numeric and physical evaluation plus mode-aware voltage gauge use their effective conductance, not a base G or fake epsilon. Actual effective G0 across opposite MAX finite voltages yields zero F/J/current/power without attempted meaningless subtraction; genuine positive override of a raw G0 base uses its actual J, true reference and physical audit. This is raw diagnostic evidence, not an accepted driven-state token. Next stage explicitly admits driven Initial/BE/BDF2 through the same genuine terminal rank and physical gate; later same-time right Event uses that same authority.

Independent actual gates: raw sign/typed domain/negative minsub late prefix, true positive midpoint Erasure, old-context identity, exact and allocated PWL sample/pin lifetime, paid chunk and cancellation boundaries, authentic old acceptance rejection with a subsequent true V2 lineage1, and real private selected G0/G2 F/J/gauge/physical proof. Actual 100,000 selected conductances with real 200,000-device chain/table V fixture and R actual 100,000 selected / 300,000 values table and two owned interior rows verify scale and resource ownership. All data authored synthetic, no external files or compatibility claim.

Actual local gates: 1,638 default and 1,676 expanded tests, zero failures, 68 explicitly ignored (the new real 100,000-selected V test separately executed). Twelve new focused public/private tests passed Debug/O3/direct optimized 1 MiB, plus actual 100k V sampling direct optimized 1 MiB and actual independent R100k program. Three strict Clippy configurations, 49 acceptance, old Node/WASM including actual schema6 V36/R, four byte-identical offline artifacts, 80+82+11 real historical raw output/fee/status groups, both actual long schema5/6 and four actual schema6 CLI cases passed. Native release ELF SHA-256 `96a5c55a5178532a17eee647ada482aa39d3a46db59090d90d14c576a5faa662`. New remote CI independently verifies this revision.

## 简体中文

显式原生V3不可变驱动表通过真实源/结构/选定器件/时间/数值pin授权。G10支持原始正负零及有限正值，非零有限负值明确拒绝；V/I及旧V1/V2语义保持。V3字面模式不可与旧接受权限混用，即使所有值均为正。复用实际既有计费与分块（真实cell9、最大256连续单元）、真实源身份验证和取消。

真实精确时间节点借用原始采样行，真实内部PWL复用原有精确二进制有理数插值及真实分配行。正负零保留既有位型规则，非零正值下溢为零仍明确Erasure，不伪造开关，不偷偷使用原始导纳。

**本轮仅真实驱动诊断，不新增驱动接受状态。** 旧直接驱动、修正、自适应、守卫、时间计划、表及Event的实际授权入口对V3明确拒绝，先认证实际结构和所有源pin再拒绝，未付后续采样或求解费。旧V2在原有条件下仍正常运行。

真实私有驱动样本和同一共享MNA数值/物理/模式参考路径使用实际选中G而非原值。实际有效G0配合两侧极限有限电压仍精确零残差/雅可比/功率，不做无意义压差；真实G2覆盖原始G0也进行真实参考与物理审计。本轮不将诊断冒称接受结果；下一轮用同一真实终态秩证书及物理门禁接入显式驱动Initial/BE/BDF2，之后再接同刻Event。

实际十万选定导纳V与R两类可扩容样例（真实行、真实内部采样所有者、资源及取消），独立验证正负零位型、真实下溢、支付/分块、旧接口拒绝及V2真实谱系1、实际私有G0/G2诊断。没有固定规模上限增加，没有第二求解器。

实际默认1638、扩展1676项零失败，68项明确忽略（新增真实十万选定V用例单独实跑）。12项独立公开/私有测试通过Debug/O3/直接优化版1MiB栈，实际十万V采样直接优化版1MiB及R真实十万程序通过；三套严格Clippy、49验收、旧Node/WASM及实际schema6 V36/R、四项离线产物逐字节一致、80+82+11组历史真实原始输出/费用/状态、实际schema5/6长记录和四个实际schema6 CLI结果通过。原生release ELF SHA-256 `96a5c55a5178532a17eee647ada482aa39d3a46db59090d90d14c576a5faa662`，远端独立验证。
