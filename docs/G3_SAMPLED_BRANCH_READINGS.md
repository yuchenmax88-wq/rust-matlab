# Experimental native branch-reading feedback (binding format 13)

Format 13 extends the existing shared MNA / backward-Euler, sealed voltage source, Shockley and prescheduled ideal switch profile. It adds a typed projection of the already accepted native branch ledger, also used by waveform capture. The initial control admission is **directed resistor current only**. No alternate device solver, new MNA stamp, or extra event solve is introduced.

```
ruat-feedback-bindings 13
profile sampled-native-hybrid-branch-readings
solver native-unified-dense-be-zoh-1
clock phase-zero-native-holds-merged-events
external-observation read-only
plant hybrid-timed-branch-readings multiport
sense resistor-current R0 U A -> feedI
```

The complete manifest still requires 2–4 sensors, including at least one admitted branch-current reading and at least one existing storage reading, and 2–4 sealed voltage drives. Terminals must match the stored physical direction; the graph input has unit A and native hold/parameter provenance rules apply. At a shared event, the current is read from the accepted left native point, **before** any due graph holds change the drives and before switch transitions. The held graph sample and right-side instantaneous current are distinct quantities. Existing result waveform roles `before current`, `after current`, and `after sampled-input` preserve that distinction. No algebraic or asynchronous continuous feedback is admitted. Formats 1–12 keep their original contracts and refuse the new role.

Independent synthetic reference: `validation/check_branch_readings.py NEW_CLI BASELINE_CLI NEW_OUT`. The oracle derives the two-state BE equation independently, applies the sampled branch current and existing clocks, and tests signed diode orientation, three grids, three package authoring variants, clock/event counts, power and energy. The focused Linux development candidate passed 2 new and 4 existing hybrid tests; 6 independent synthetic cases, 18 package variants, 2,712 unique reference rows passed. Largest absolute difference across compared SI fields was 3.47e-15; max BE energy defect 1.14e-17 J. This is the bounded discrete contract, not general physical topology, real measured calibration, or a speed claim.

## 中文说明

v13 的统一支路读数投影复用已有 MNA 解和结果波形读数，首阶段只允许有向电阻电流。保留原储能状态传感器、密封端口与 2–4 路边界；采样使用驱动和开关更新前的左侧值，保持值不等于更新后的瞬时电流。旧格式仍拒绝新的角色。不增加求解器或事件求解，不宣称任意物理系统兼容。数值对照、原有拒绝门禁和数据来源规则保持。
