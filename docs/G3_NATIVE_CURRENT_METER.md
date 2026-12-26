# Native through-current meter and meter-controlled sources

Existing production Physics v2 treats an ideal current probe as a zero-drop branch with a signed current unknown. The native project now preserves the relationship between the branch a controller reads and the branch it drives. It **does not** replace a reading with a constant, an externally supplied measurement, or unsigned current magnitude. No numerical solver is changed.

## What an author locks

The project container stays `ruat-workbench-physics 2`. A new bindings version is necessary because a meter has **no scalar parameter**: inventing a 0-ohm device database revision for it would confuse an ideal constraint with a resistor. A meter project declares `ruat-mixed-bindings 3`, profile `native-oriented-with-meters`, the existing native solver, reference and nodes. It then lists *all* through-current probes exactly once in ID order, even when no device reads a probe:

```text
current-meter M X Z
current-meter M2 K Z
```

Positive meter current travels from the first named terminal to the second. Old scalar-only or M1-only files are not rewritten. An old reader rejects the new format. A meter-free project continues using its original scalar profile. Extra, missing, repeated or out-of-order meter declarations, stale directions and voltage-sensor substitutions are refused.

The two dimensionally distinct gain rows below both use `M` from X to Z. The leading pair is the controller's output, not the meter's terminals:

```text
F:Z:Y:meter:M:X:Z:current-gain gain@1
H:W:Z:meter:M:X:Z:transresistance trans@1
```

The CCCS output current is gain × signed meter current (use literal unit `1`). The CCVS output voltage is transresistance × signed meter current. The **deck** retains its native unit `ohm`; the **database** can explicitly describe a signed transfer coefficient in `V/A` including zero. Positive literal `ohm` also matches only the transresistance role. Negative or zero named-ohm records retain the existing passive-parameter refusal; other algebraic spellings are not accepted as transfer units. Thus −300 V/A and +300 V/A describe opposite controllers with the same source and meter orientations; no backend or passive resistor policy was loosened. A revision is not approved by passing the numerical comparison.

## Result evidence

The [synthetic reference](../validation/fixtures/g3_meter_control/CONTRACT.md) comes from an RC closed-form solution and integrated continuous-time power, not another RUAT run. Twenty relocated workbench runs exercise five circuit/port configurations on three step sizes plus fine-grid permutations. They cover two signed meter readings, independently referenced or unused meters, CCCS/CCVS output directions, transient voltages, currents and signed controlled-source energy. The 1025-point runs have maximum observed error 0.630 µV, 1.58 nA and 1.04e−11 J; the ideal meters' voltage drop remained zero.

Three algebraic-feedback calculations validate m=1/(1−g) with the actual meter in the control loop. The inconsistent g=1 case is refused by the existing MNA solver rather than published. A separate same-net comparison proves +300 ohm and +300 V/A records give identical results, while 0 V/A gives the correct different output. The old direct CLI is also checked byte for byte on every case; it is *not* the independent accuracy oracle. For the 20 ordinary scenarios, the previous workbench rejects the new asset without executing it. The extended mutation gate covers 82 scalar rows over seven fixture families and 664 refusals, including structural ports/references and output collision checks.

```sh
D=validation/fixtures/g3_meter_control
ruat workbench physical-project-pack-mixed "$D/meter.tsv" "$D/meter.physics" "$D/meter.lock" meter.ruap
ruat workbench physical-project-run meter.ruap fresh-results
python3 -B validation/check_meter_workspace.py NEW_RUAT PREVIOUS_BJT_RUAT
python3 -B validation/check_native_lock_field_coverage.py NEW_RUAT
```

This remains an ideal finite native model. Voltage-only probes, real meter burden/bandwidth/calibration, imported signals, signal–physical graph coupling, Windows and MATLAB are not certified by this check.
