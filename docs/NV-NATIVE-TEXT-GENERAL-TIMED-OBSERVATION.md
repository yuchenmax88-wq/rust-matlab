# Native Text6 general timed observation CLI (N6a7b)

The general timed physical file service now has a direct offline command which executes the same native solver and automatically selected right-hand program. It streams actual accepted states, canonical sparse LU proof and typed lower failures; it does not introduce a solver, substitute a rank certificate, or relabel schema7.

## Command

```text
ruat native-physics-general-timed-plan FILE --observe-all|--observe-range START:COUNT
  --resident-bytes B --work-credits W --payload-bytes P --metadata-bytes M
  --owner-slots O --pin-slots I --reservation-slots R --input-bytes F --response-bytes S
  --correction-profile ordinary-f64|certified-pivots
  --correction-scaling none|exact-power-of-two-rows --correction-fill-slots N
  --solve-audit rounded-componentwise|exact-componentwise --solve-relative-tolerance T
  --terminal-scaling none|exact-power-of-two-rows --terminal-fill-slots N
```

All seven linear policy flags are required; the terminal factor is always certified. The caller supplies resources and factor fill capacity explicitly; a genuine insufficient factor budget, unprovable pivot, floating system, strict numerical or physical refusal stays a failure. The command accepts only Text6; the older commands and schema6/7 remain separate.

## Schema8

One actual state group consists of `state_begin`, exactly one `linear_proof`, bounded observation chunks of up to 32 points, and `state_end`. The header records the actual linear policy. Each proof includes the real referenced-gauge receipt, canonical CSC owner identifiers, terminal factor/rank and completed correction progress. Completed historical factor and solve identifiers are evidence, not claims that scratch owners are still live. Numerical proof is not automatically a claim of physical/model validity; the same physical audit gates acceptance.

A post-initial actual lower failure may emit `linear_failure_prefix` and `linear_failure_active` followed by the base failure and footer if resources permit. The prefix records only actually completed lower work, and the active frame records the actual failed direction and bounded typed cause, including exact residual interval evidence when present. Initial/ingress failures have no fabricated output stream. One shared 4096-byte LF-inclusive line buffer and genuine metered work/payload/output path remain; partial write, flush error and cancellation never fabricate a committed group or replay an accepted event.

The new Rust observation result exposes common progress plus the actual proof-flush count and two diagnostic-flush flags, updated only after confirmed flush. Accepted and emitted states, authorized and flushed bytes are separate. Exit0 requires genuine exhausted/confirmed terminal and fully emitted successful footer; other cases return 2. Earlier Rust frame variants retain their order and measured layout; the new public enum variants mean exhaustive source-level matches may need to be extended. Old schema6/7 bytes, charges and legacy metadata are verified separately. The decoder/browser still does not consume schema8 until the next independently validated stage.

## Independent evidence

The actual release CLI scorer tests all eight correction/scaling/audit policy combinations, signed-zero tolerance, all and range selection, true floating, singular zero-column, uncertified pivot, correction fill and exact residual failure, exterior sampling, successful formerly-unproven matrix, and terminal/preconsumer refusal. Exact one-third residual ratio is independently derived as 1/(2^55-1). Actual 100,000 unknowns, 4 committed states and 400,000 selected observations occupy 12,514 frames, including 12,500 observation chunks. The generated raw stream is 34,278,242 bytes and has SHA256 `4be01e26448dbc54120f984005e989ce5deebd84dfad0f390ea10dba49c949d4`. Independent R uses an actual separate connected 100,000 unknowns and 400,000 observations, and 120 every-frame response/payload/work one-short cases, every partial write/flush case, five private hook/layout checks.

The original V and R preregistrations remain frozen. Three wide R fixture capacities were corrected from 51 (actual 17 V/G blocks have 51 initial nonzeros) to the mathematical 68 needed for one nonzero Schur fill per block, preserving actual failure logs and all numeric/resource assertions. A noinline fixture-phase split preserves every case at the standard Debug stack limit; no solver or capacity validation was weakened. Rust type-alias constructor, temporary lifetimes and identity iterator lint were mechanical fixture corrections.

### Local executed gates

Default 1,842 and expanded 1,880 tests, zero failures; 82 explicitly ignored. Fifteen new public/private focused tests passed Debug, optimized O3 and direct optimized 1 MiB (private test-harness O3 without LTO; public and canonical product retain original release LTO). Two independent genuine connected 100,000-unknown validations, including separately executed ignored V scale, and prior N6a1 LU, N6a2 actual MNA and N6a3 driven and N6a4 direct Event and N6a5 timed and N6a6 roster and N6a7a Text6 scales passed. All 49 acceptance, strict three Clippy settings, actual schema7 400,000 observations, 29 exact prior raw files, recorded WASM/Node and 173 historical raw groups plus actual long schema5/6 passed. Native canonical artifact 8,902,360 bytes under the 9 MiB packaging guard (SHA `7f3b95f0bda820bf620921f4b570a22c50eba0f1160ac5e157223b3d59dda3b3`). Exact new remote CI is separate.

## 简体中文

Text6通用物理工程现有真正离线命令行入口，沿用共享真实稀疏LU和自动Event轨迹。线性后端、修正模式、缩放、填充容量、求解审计与容差由调用者明确选择，终端固定认证主元。没有隐藏回退和虚构证明。

schema8每个真实已接受状态由state_begin、唯一linear_proof、按32个值分块的观测以及state_end组成。真实证明包含引用电压、CSC、终端秩与已有修正回执；历史所有者身份是证据而非存活声明。物理审核仍是独立接受条件。失败记录真实完成前缀和失败活动方向及类型化诊断，原始残差保留有符号区间；不伪造初值成功、事件提交或尾帧。

共享单个4096字节行缓冲区及实测资源计费；授权/完整写出、已接受/已输出分别统计。独立实际flush之后才增加证明计数或对应失败标志。旧schema6/7逐字节与资源协议保留，新增Rust枚举分支可能要求调用者扩展穷举匹配。下一步才是schema8解码和离线查看器。

实际独立CLI验证8种策略组合、大型全量与范围、真实浮空/奇异/不可认证主元/填充不足/精确残差拒绝等。真实100,000未知量共4个已接受状态、400,000观测、12,514帧，输出34,278,242字节。R另有独立十万未知量、40万观测，120个真实逐帧资源/响应一短、逐帧部分写与flush失败、5项真实私有钩子和布局校验。原始预注册保留；17个V/G块真实51个初始非零项和17个Schur填充项，夹具容量修正为68，不放宽数值或资源断言。测试阶段拆分保持标准栈限制。

### 实测

默认1,842、扩展1,880项测试零失败，82项明确忽略。15项新增公开/私有专项通过Debug/O3/直接优化版1MiB（私有测试编译O3但不启用LTO；正式产品与公开验收保持原发布LTO配置），独立V/R两套真实十万未知量连接电路（V忽略大型单独实测），及此前独立稀疏LU、通用MNA、动态驱动、同刻Event和定时轨迹、自动名单及Text6十万规模通过。49验收、三套严格Clippy、schema7实际40万观测与29份旧原始文件逐字节、WASM/Node、173组历史原始输出及长schema5/6通过。原生构建产物8,902,360字节，符合9MiB包装限制；新提交远端CI另验。
