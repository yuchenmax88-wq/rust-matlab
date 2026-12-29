# Shared physical stamp consolidation: independent synthetic evidence

This is a source-independent check of the actual existing parsed physical execution after the internal C/L stamp extraction. It does not establish a new generic native transient API. The generator uses exact Python Fraction arithmetic to solve reduced physical equations independently from the Rust evaluator.

From the repository root:

```bash
cargo build --locked --offline --release --bin ruat
python3 -I -B validation/native-transient-t0/oracle.py > /tmp/reference-t0.json
cmp /tmp/reference-t0.json validation/native-transient-t0/reference.json
python3 -I -B validation/native-transient-t0/oracle.py target/release/ruat
```

The four synthetic networks cover RC with clipped half-step BDF2, RL with clipped quarter-step BE, signed coupled LC storage and an RL switch with off-grid closure and aligned opening. The oracle checks actual time and channel identity, voltage/current/signed power, energy endpoints, KCL, measured power balance, numerical method counts, and event history reset. It uses physical tolerances rather than requiring historical report serialization. Observed Linux O3 executable SHA-256: `1054a0ce9cbaa4ca8e6686ee8eab400ecb878e6f693df3532456d11e40d70842`.

The recorded run passed four networks and 119 actual audit rows. Maximum observed absolute difference among V/A/W quantities was 8.882e-16 (individual units; not a dimensionless aggregate). Maximum absolute net power imbalance was 8.882e-16 W. The observed JSONL is synthetic and contains no private measurements. It does not assert zero numerical energy dissipation, universal topology support, MATLAB parity or performance superiority.

中文：四个独立有理数合成用例验证共享电容、电感印章提取之后的实际原有物理执行路径。覆盖 RC、RL、耦合 LC、开关历史重启及变终点步长，实际 119 条审计记录通过。该证据不代表已支持通用原生瞬态求解，不属于 MATLAB 对拍或性能结论。
