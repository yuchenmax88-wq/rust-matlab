# Offline native timed-plan waveform viewer (N5a3b2d)

[English](#english) | [简体中文](#简体中文)

## English

The standalone offline `NativePhysicsViewer.html` now offers an explicit schema6 recorded timed-plan mode. It uses the same compiled [Rust incremental decoder](NV-NATIVE-MNA-TIMED-PLAN-RECORDED.md) and its actual typed state records, with a bounded new WASM interface. No independent JavaScript JSON parser or numerical engine, no network connection. Old schema2/3/5 modes and their ABI are preserved.

Build and open locally:

```sh
cargo run --release --locked --offline --example offline
# open target/NativePhysicsViewer.html in your browser
```

Select timed-plan schema6 mode, then choose a real result file from [the actual CLI](NV-NATIVE-MNA-TIMED-PLAN-CLI.md). Set the absolute selected index, actual input/viewport caps and point budget. Click Load to replay the same file or select another local file. The viewer plots only selected complete actual state groups, with independently validated raw bits, unit V/A, true ordinal/time and actual reported/complete/delivered progress. A partial final group is not plotted. Typed failure and incomplete/cancelled status stay separate from complete recorded result; this is a recorded waveform view, not live simulation or independent external authentication.

Two independently sampled classes (ordinary and actual Event) retain the first, last, earliest min and earliest max representatives per ordinal bin with bounded actual allocation. The compact retained Event stores its actual preceding complete selected-coordinate witness even if that ordinary point was removed by sampling; the witness is not another delivered state. Time mode shows the true before ring and after diamond at the same raw time. Ordinal mode shows their genuine distinct state ordinals, not interpolation. No invented connecting segment or fake event marker is added. Inspect a retained point for actual raw value/time, lineage, owner IDs and actual before/after witness.

Independent evidence uses eight genuine native CLI recordings: small/range/initial/failure, variable BDF2, exterior, actual connected scale range and a real 49-state triangular trajectory with 24 true timed changes; classwise earliest ties, aggressive budgets 8/9/16/17/49, and before witnesses whose old ordinary point was decimated are independently checked. New actual WASM ABI verification exercises 18 cases with two chunk partitions, all 35 point fields, 26 progress, 13 header, 18 End and 16 Failure fields, plus partial/cap/cancel and old-mode isolation. See `validation/native-timed-plan-preview-v/` and `validation/native-timed-plan-preview-r/` for real recordings and external test-only oracles.

### Verified local gates / browser status

1,592 default and 1,630 expanded tests passed, zero failures and 61 explicitly ignored. Nine independent native V/R preview tests passed Debug, optimized O3 and direct O3 1 MiB stack. Rebuilt actual native ELF SHA-256 `354d3067693043018b05545e3ef268f76260b9308e79402e4aa127ceb1ad1509` and all four artifact hashes reproduced. Real new viewer HTML SHA-256 `ae34d4c1322b1a6012cd33ff4c1676d369d053d3b27bbd12b97f5318ba794cab`; actual viewer WASM SHA-256 `3c5f953b4edfe53667e7c5d3c870c281014cc62d08098fc08f4eaf5481093e81`. Existing Workbench HTML/WASM unchanged. Actual new V36 ABI cases plus independent R WASM and all previous Node tests passed; 49 acceptance checks and all three Clippy configurations passed. Previous 80+82+11 raw outputs/status, real 24-transition schema5 and four schema6 CLI records byte-identical. Actual new long CLI trace byte-identical to independent verified producer, 49 states/24 Events/294 scalar values/149 frames. Native tests do not substitute for actual browser.

Actual browser screenshot gate: [Linux CI on source ffa2bb1](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53081096327) passed in Chromium 159.0.8154.112. Eighteen actual schema6 offline local-file scenarios, rendering/inspector checks, zero external requests, zero page errors. The artifact ZIP SHA-256 is `c7b0d1337f8d9f1125be359055be62a9045475be51854e9b18329b8512d8bb51`. [Raw browser evidence](assets/native-timed-plan-browser-evidence.json).

<p align="center">
  <img src="assets/native-timed-plan-time.png" alt="Actual timed Event before and after at the same time" width="48%">
  <img src="assets/native-timed-plan-decimated.png" alt="Actual bounded 49-state 24-Event record, actual representatives only" width="48%">
</p>

[Actual incomplete recording screenshot](assets/native-timed-plan-partial.png): the final incomplete group is not plotted. All images are original browser artifact bytes, no fabricated render.

## 简体中文

独立离线页面 `NativePhysicsViewer.html` 增加明确schema6真实定时计划回放模式，复用已验收[原生Rust流式解码器](NV-NATIVE-MNA-TIMED-PLAN-RECORDED.md)与真实类型化状态，通过有界WASM接口显示。没有另一套JavaScript JSON解析器、数值求解器或网络请求；旧schema2/3/5模式与ABI保留。

按上方命令构建，浏览器本地打开 `target/NativePhysicsViewer.html`，选择schema6定时计划模式，载入[真实CLI](NV-NATIVE-MNA-TIMED-PLAN-CLI.md)输出。可配置实际绝对观察坐标、点预算、输入与显示内存限额；重复同一文件按Load。只显示完整真实状态组的选中数据，核验真实位型、V/A单位、真实序号/时间，报告已接收、已完成、实际交付前缀；部分组不绘制为完成点。真实物理错误、未完成和取消明确显示，不冒称真正运行求解器或外部认证。

普通点/Event两类独立分桶，保留最早并列极值及首尾代表，严格实际有界内存。事件点携带真实紧邻已完成的前态见证，即便旧普通点已被抽稀；不把见证重复计为另一个交付状态。时间视图显示同一真实时刻的前态圈与后态菱形，序号视图保留真实不同序号，不虚构中间连接段。检查器展示真实原始值/时间、状态谱系及实际所有者、事件前后见证。

八份真实CLI记录（全量/范围/仅初始/失败、变步BDF2、外推拒绝、连通大规模范围和49真实状态24真实Event三角形轨迹）独立抽稀验证。点预算8/9/16/17/49、两类最早并列极值及真实被抽稀的前态见证均核验。新实际WASM ABI覆盖18组数据两种分块，35个点字段、26进度、13头部、18终止、16失败字段，另含部分/容量/取消和旧模式隔离。实际数据及独立验证见 `validation/native-timed-plan-preview-v/` 与 `validation/native-timed-plan-preview-r/`。

本地默认1,592项、扩展1,630项零失败，61项明确忽略。9项独立原生V/R通过Debug/O3/直接1MiB栈；实际新WASM V36组字段及R容量/事件前态验证通过，旧Node测试、49验收和三套Clippy全部通过。实际新查看器HTML SHA-256 `ae34d4c1322b1a6012cd33ff4c1676d369d053d3b27bbd12b97f5318ba794cab`，WASM SHA-256 `3c5f953b4edfe53667e7c5d3c870c281014cc62d08098fc08f4eaf5481093e81`，实际二次构建四个产物哈希一致，旧Workbench不变。原生CLI ELF SHA-256 `354d3067693043018b05545e3ef268f76260b9308e79402e4aa127ceb1ad1509`。历史80+82+11原始输出/状态、真实schema5长记录和四个schema6 CLI原始记录完全逐字节一致；新49状态24事件真实CLI长结果与独立实测完全相同。原生和Node不替代实际浏览器。

实际[Linux离线Chromium验收](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53081096327)在源码ffa2bb1上通过，版本159.0.8154.112，18项真实schema6浏览器场景、零外部请求和页面错误。[原始浏览器证据](assets/native-timed-plan-browser-evidence.json)，[真实时刻截图](assets/native-timed-plan-time.png)、[真实49状态24事件采样截图](assets/native-timed-plan-decimated.png)、[真实不完整记录截图](assets/native-timed-plan-partial.png)。截图来自同一次CI原始产物，保留原始字节。
