# Live Workbench refined native physics series (N2d5e)

The explicit refined selected-series service uses exactly one actual native
physical-refinement run and the shared schema-3 decoder. There is no second
simulation pass or retained complete waveform. The original strict
`workbench native-physics-series` command, projection schema 1, and native
CLI default/refusal semantics remain unchanged. The new command is an
explicit opt-in, not an automatic fallback.

## Run an actual selected series

```sh
cargo build --locked --offline --release --bin ruat
target/release/ruat workbench native-physics-refined-series \
  validation/native-physics-refined/fixtures/nonmonotonic_rc.txt --format text \
  --series-index 0 --series-input-bytes 1048576 --series-output-bytes 1048576 \
  --observe-all --resident-bytes 134217728 --work-credits 1000000000 \
  --payload-bytes 33554432 --metadata-bytes 1000000 --owner-slots 96 \
  --pin-slots 128 --reservation-slots 48 --input-bytes 65536 \
  --response-bytes 1048576
```

The matching binary deck uses the same command with explicit or default
binary format. Select current index 1 or a nonempty contiguous range
`--observe-range START:COUNT`. The redundant `--physical-refinement` flag is
invalid for this command as well as the original strict selected-series
command; the explicit command chooses the mode. Supplying conflicting
selection or zero series budget is rejected before file input.

## Genuine output and failure boundaries

The new projection schema 2 uses scope
`native-workbench-selected-refined-series-v2`, underlying raw schema 3. A
header is followed by complete selected points and, only after genuine
native success plus receipt reconciliation, a terminal series record.
A point with a completed repair includes its compact genuine repair
record; otherwise `physical_refinement` is null. The point and repair
are encoded together in one bounded output frame and become logically
emitted only after actual writer flush succeeds. A failed physical write
or flush can still leave already written physical bytes; the logical
emitted prefix is not a promise of physical rollback.

Raw input and projected output each have their own explicit byte budget.
The existing native physical ledger, typed authority, physical audit and
actual receipt are unchanged. A genuine lower refusal retains its actual
complete prefix; consumer failure after actual native success preserves
that success separately instead of inventing a native failure or a footer.
See the [raw producer](NV-NATIVE-PHYSICS-REFINED-OBSERVATIONS.md) and
[recorded viewer](NV-NATIVE-PHYSICS-RECORDED-REFINEMENT.md) for the underlying
recorded format. The projected series is not the raw recording to open in
the offline viewer.

## Verified scope

Actual debug and optimized direct tests (2 MiB / 1 MiB test-thread stacks) passed seven independent
resource groups each, including actual one-short input/output, partial writes and
flush failures, cancellation and exact native authority/prefix. The separate
real context probe saw one actual host context per invocation, including
lower failure and post-native output failure; all committed/pending
resources were released. Actual debug CLI passed 38 and optimized CLI passed 40 independent projection
cases using genuine synthetic raw producer references. All 156 common
actual output/status files were byte-identical. The two additional optimized
scale cases used a genuine connected 100,000-node model (200,000 unknowns),
selecting voltage index 99,999 and current index 100,000 across five
accepted equilibrium states (1 V and 0 A respectively). Both actual raw
streams were 10,599 bytes and matched the previous independently verified
raw SHA; the projected selected points were scored independently. The clean release public scorer repeated all 40 cases. Full local gates passed: 1,227 default and 1,265 expanded tests (zero failures, 40 explicitly ignored each), 49 independent acceptance checks, strict Clippy, offline WASM/Node and original CLI raw stream regression. Ordinary strict projection and existing ABI regression are retained. Remote CI remains a separate gate. This is not a
general convergence, performance, RSS or MATLAB-compatibility claim.

## 中文说明

新增明确的实时工作台原生物理修正序列命令，只有一次真实求解，
复用原生 schema 3 流和同一解码器，不保留全量轨迹或重复仿真。
旧严格命令和文件格式保持不变。新投影 schema 2 的选定数据点及
真实修正证据合并写入同一有界帧，实际写入及 flush 成功后才提交
逻辑输出；失败可能已经存在一部分物理字节，不声称能回滚
任意外部写入器。原生成功与后续消费者失败分别保留，严谨区分
真实完成、已输出和已计费前缀。调试版2MiB及优化版1MiB直接调用各7组资源验收通过，CLI独立验收分别38与40项，156份共同实际输出逐字节一致。真实连通十万节点模型五个平衡状态，选定99999电压1V、100000电流0A通过独立验收。全量本地默认1227/扩展1265项零失败（各40项明确忽略），49项验收、严格Clippy、离线WASM/Node、旧严格记录回归及干净优化版公开40项通过。远端CI另行验收。
