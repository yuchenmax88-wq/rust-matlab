# Native schema8 incremental general timed-plan decoder (N6a7c)

The same strict incremental Rust parser and single 4096-byte line assembler used by schema6/7 now has a separate schema8 profile. The reader validates the authentic general solver proof and typed failure prefix; it does not solve the circuit or independently authenticate hidden producer data. The existing legacy readers still reject schema8, with identical legacy typed layout/role evidence and wire behavior.

## API and admission

NativePhysicsGeneralTimedPlanRecordedFrameDecoderV1 and NativePhysicsGeneralTimedPlanRecordedDecoderV1 accept one caller-selected observation index. The new progress wrapper retains old common progress plus proof frame count and advisory failure prefix/active flags. Every active state requires exactly one validated linear_proof before observations and state_end. A Point is delivered only after the complete selected state's final frame; incomplete or bad proof has no committed Point. New typed events also expose bounded validated borrowed raw proof/diagnostic text for the current callback only. No JSON DOM, parallel parser, extra line buffer, or retained nested raw strings. The new explicit profile is distinct from schema6/7 and the browser viewer will be integrated in the next stage.

The parser checks fixed field order and enum variants, actual source/CSC/rank and policy consistency, checked normalized exact ratio comparison without floating conversion or unbounded shifts, typed failure stage/prefix and residual evidence. It distinguishes simultaneously live ownership and retired IDs: authentic producer results can reuse a previously retired RHS slot in the final accepted state with later generation, or a retired solve output slot in a terminal factor. These are recorded identity consistency checks, not claims that historical owners are live. Success proof's solver aggregate is a wire consistency check; the original hidden backend state cannot be authenticated by reading the record. Footer work is at least the checked sum of known disjoint charges, not fabricated exact producer work.

Failure prefix and active direction must precede the base failure and terminal frame. Advisory diagnostics do not publish a state. Every direct frame uses one bounded candidate and only commits after complete object and trailing syntax validation; rejection leaves actual state/ownership/counters untouched and permits authentic direct replay. Stream-level failure is sticky, with actual received, decoded and delivered counts distinct and no callback replay; cancellation after a callback preserves only the work genuinely delivered. Whole admitted chunk bytes may exceed parsed bytes after interruption.

The new semantic role envelope explicitly includes nested parser receipt/ratio/error/temporal ownership phases and the one actual candidate; separate Frame/Stream/delivery roles checked using actual size_of and independent named phases. No buffer or stack increase, legacy role/inline sizes checked exactly (not a claim of Rust repr ABI).

## Independent actual evidence

The prior executable's actual raw corpus was archived and all 92 files hashed. Two independent mathematical/resource validators read the 20 actual schema8 streams with 92 successful proof frames and 23 authentic last-direction reuses; both retired RHS→final x and solve output→terminal factor later-generation reuse occur in all 23. Verified genuine floating, singular, uncertified, correction fill, exact solver residual and exterior failures. Actual full-scale raw member SHA256 4be01e26448dbc54120f984005e989ce5deebd84dfad0f390ea10dba49c949d4, 34,278,242 bytes, 12,514 frames and 400,000 observations. Each selected-index decoder invocation validates all 400,000 observations but emits exactly four selected accepted Points at indices 0, 50,000, or 99,999. Separate real range fixtures and old streams are preserved. The full raw member is not committed as a 34MB Git blob; CI executes the actual producer, compares every output digest and passes that output into the decoder.

The source-free V/R packages and failed/modified fixture boundaries remain traceable: first array coercion correction, independent actual role formula review and exact FillLimit slot/cap/need relationship (source-proven InsertFill), mechanical Rust lint only. No weakened tests, larger buffer or stack, or silently changed solve.

### Local executed gates

Default 1,853 and expanded 1,891 tests, zero failures; 84 explicitly ignored. Eleven new public/private focused tests passed Debug, optimized O3 and direct optimized 1 MiB (private test-harness O3 without LTO; public and canonical product retain original release LTO). Actual 400,000-observation schema8 V stream at three selected indices and R independent stdin at three indices Debug and optimized direct1MiB, and prior N6a1 LU, N6a2 actual MNA and N6a3 driven and N6a4 direct Event and N6a5 timed and N6a6 roster and N6a7a Text6 scales passed. All 49 acceptance, strict three Clippy settings, actual schema7 400,000 observations, 29 exact prior raw files, recorded WASM/Node and 173 historical raw groups plus actual long schema5/6 passed. Native canonical artifact 8,902,408 bytes under the 9 MiB packaging guard (SHA `c4af3fcc7858064f382adf375ecd0ca1dea1cc05224960cf6519b3236c98d9ea`). Exact new remote CI is separate.

## 简体中文

schema8真实增量解码器采用与schema6/7同一严格解析器和单个4096字节行缓冲区，通过独立新profile检查真实通用物理证明和类型化失败前缀。调用者选择一个观测索引；每个完整状态必须先验证唯一证明再接收观测，直到state_end才发布该索引的Point。失败前缀、活动方向为咨询性诊断，不是新接受状态。直接帧原子候选拒绝不推进实际状态；流式失败保持粘性，真实收到、解码、交付分别计数，不重放。

严格检查字段顺序、类型、稀疏秩、数值策略、精确整数比值、失败前缀与资源工作量下界。历史所有者身份允许真实退役槽位随generation增长而重复使用，不把历史回执当成仍存活。权威数值准确性仍由真实求解器和独立数学对照保证，解码器只能检查记录内部可证明的一致性。新增角色计算明确计入实际嵌套解析、错误、时序所有权检查的固定开销，无额外缓冲，旧角色/大小独立核验。

真实归档92份文件，20条schema8流、92个成功证明、23次有效历史复用。大型真实34.28MB输出包含12,514帧、40万观测；分别以0、50,000、99,999索引完整扫描各40万观测，每次只在四个完整状态后交付四个真实Point，不把观测数冒充回调数。CI由实际产生器重新生成并逐个核对原始SHA，旧schema6/7内容保持独立。本阶段完成Rust解码器，离线WASM工作台查看器下一轮接入。

### 实测

默认1,853、扩展1,891项测试零失败，84项明确忽略。11项新增公开/私有专项通过Debug/O3/直接优化版1MiB（私有测试编译O3但不启用LTO；正式产品与公开验收保持原发布LTO配置），真实schema8四十万观测的V三索引全量扫描、R三索引标准Debug与优化1MiB逐次扫描，及此前独立稀疏LU、通用MNA、动态驱动、同刻Event和定时轨迹、自动名单及Text6十万规模通过。49验收、三套严格Clippy、schema7实际40万观测与29份旧原始文件逐字节、WASM/Node、173组历史原始输出及长schema5/6通过。原生构建产物8,902,408字节，符合9MiB包装限制；新提交远端CI另验。
