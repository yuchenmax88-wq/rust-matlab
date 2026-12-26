# Directed RL current PI: same native graph memory, different physical quantity

Binding version 5 uses the same eight-block memory, queue and scheduling contract as [RC PI](G3_SAMPLED_PI.md), but feedback runs from the actual stamped inductor-current coordinate in its authored terminal direction. It does not integrate coil voltage to manufacture a measurement. The actuator is a voltage source. Reference/error are A, Kp is a signed transfer ratio **V/A**, Ki is **V/A/s** (the flat native spelling of V/(A·s)), integral-rate input is V/s, integral initial value and P/I contributions are V. Passive resistance or ohm/s spellings do not substitute for declared controller gains.

At n: promote I queued at n−1 or the initial V bias at zero; sample e=target−iL; the graph publishes P+I and queues I+T*Ki*e for the *next* tick. Hold source and graph outputs on physical substeps. At a tick both right and left currents agree while coil voltage may jump; the last row does not emit a future contribution. Pack uses a native mixed physical snapshot and the same locked sampled-project envelope. Its three extra columns above the original RL P schema are sampled_error_A, sampled_p_V and sampled_integral_V, read from actual graph ports. All prior profile headers, commands and outputs remain unchanged.

Example:
```sh
f=validation/fixtures/g3_sampled_rl_pi
ruat workbench physical-project-pack-mixed "$f/plant.tsv" "$f/plant.physics" "$f/plant.lock" plant.ruap
ruat workbench physical-project-feedback-pack plant.ruap "$f/controller.graph" "$f/feedback.lock" pi.ruaf
ruat workbench physical-project-feedback-run pi.ruaf > series.csv
```
Pack: 0. Successful synthetic run: 3 with CSV. Failure: 2 and no CSV. See [frozen acceptance](../validation/fixtures/g3_sampled_rl_pi/CONTRACT.md) and [real CLI checker](../validation/check_sampled_rl_pi.py). Four signed networks/controllers on three grids: 5,388 rows and 108 tick boundaries. Discrete BE errors ≤1.56e−15 A and ≤7.11e−15 V; finest exact continuous errors ≤0.137 mA state, ≤0.392 mV command. No current jumps, integral-update residual ≤2.78e−17 V, maximum magnetic energy identity defect ≤1.74e−18 J. Forty-one malformed/out-of-scope cases refused.

Only one L, one voltage source, resistors and the enrolled eight-block PI graph. Controller gains may be zero or negative, but stable feedback is not guaranteed by the file format. No saturation/anti-windup, derivative, arbitrary graph mapping, async timing, hardware calibration or MATLAB speed claim. Synthetic Linux evidence, not a public release.
