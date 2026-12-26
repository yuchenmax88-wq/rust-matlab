# Native-oriented workspaces: independent DC voltage and current sources

The physical engine already knows both laws. This change exposes the signed constants to the existing project-lock validator; it does not change solver assembly, scheduling or numerical tolerances.

- `Source:from:to:dc-voltage` (V) prescribes V(from)−V(to). The branch's current is solved.
- `Source:from:to:dc-current` (A) prescribes signed current from `from` to `to`. The branch's voltage is solved.

Neither law creates a ground reference in project metadata. A constant current alone does not anchor a floating component. Negative setpoints and SI prefixes are valid; reversing terminals without fixing the manifest is refused. These are not a VCVS's dimensionless gain, a VCCS's transconductance, an AC amplitude or a time-series input. Older native-oriented readers reject projects containing a new source law, rather than discarding it. No graph, external observation or imported script drives a source in this format.

The [small runnable fixture](../validation/fixtures/g3_dc_sources/rail.physics) has a resistor-fed capacitor, shunt and a current bias. From the repository root:

```sh
D=validation/fixtures/g3_dc_sources
ruat workbench physical-project-pack-mixed "$D/rail.tsv" "$D/rail.physics" "$D/rail.lock" dc.ruap
ruat workbench physical-project-run dc.ruap new-dc-result
```

Pack and inspection do not execute the model. Explicit successful native simulation returns 3 (unchecked); there is no automatic review-state promotion.

## Checked cases and scope

The [frozen oracle](../validation/fixtures/g3_dc_sources/CONTRACT.md) is an analytical RC solution using 64 decimal significant digits, with exact integrals for source energy, dissipated heat and stored energy. Along with grounded drives it covers a floating voltage source between two non-reference nodes with a resistive return, reversed terminals and negative setpoints, current-only and voltage-only excited RC circuits. This is not a measurement or a claim that every network with ideal sources is well conditioned.

Run `python3 -B validation/check_dc_workspace.py NEW_RUAT PRECEDING_VCVS_RUAT`. All 20 relocated project runs (five circuit/connection cases × three grids, plus the fine-grid declaration permutations) reproduced the standalone baseline's waveforms, audit and summary byte for byte. All 20 were explicitly refused by the preceding project reader. On the 1025-point fine grids the worst observed errors were 17.49 µV and 0.1010 µA, maximum net-energy defect 7.55e−11 J. Source absorbed power spanned −11.875 mW to +1.640 mW. The expanded `validation/check_native_lock_field_coverage.py` exercises 43 marked values and 24 ordered terminal pairs across four fixture families, with 341 refused calls.

Current-meter ports, CCCS and CCVS have a [separate structural profile](G3_NATIVE_CURRENT_METER.md). The [ordered reciprocal NPN contract](G3_NATIVE_BJT_PINS.md) covers individual transistor parameter records. Independent harmonic sources have their [separate lock contract](G3_NATIVE_SINUSOIDAL_SOURCES.md). There is no hardware, Windows, MATLAB or graph/physical runtime-coupling claim. External measurements would be a different test.
