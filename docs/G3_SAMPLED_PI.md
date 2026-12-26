# One real stateful sampled PI graph on a native RC plant (private Linux)

Binding version 4 enrolls one capacitor, one independent voltage source and a linear resistive network. The feedback signal is the authored signed capacitor voltage. A single eight-block graph computes signed voltage error, P term, integral rate (V/s), discrete integration to V and final P+I sum. The physical engine takes that sum's native port, not a scope value. All actual accumulation and memory queue updates happen in the existing graph `discrete_integrator`, not in a parallel control equation. The MNA and feedback scheduler are unchanged in their numerical methods. Five distinct locked revisions specify the common period [s], setpoint [V], Kp [1], signed Ki [1/s], and initial integral *contribution* [V].

At each tick read the arrived capacitor voltage; promote last tick's queued integral (initial bias at t=0). Use this integral and current error to command the source. Queue the next integral from the current sampled error. Native physical algebraic variables are then recomputed under that command with unchanged capacitor voltage. Between ticks the plant advances with BE; the controller does **not** accumulate per physical step. The final sample publishes its own command and current integral, not the value queued beyond the end. A fresh run starts from the declared initials. No saturation, conditional integration, reset, anti-windup, PID derivative, async clock, continuing-from-checkpoint or mixed RLC PI support is claimed.

From the source root (run in a fresh writable directory for the output files):
```sh
f=validation/fixtures/g3_sampled_pi
ruat workbench physical-project-pack-mixed "$f/plant.tsv" "$f/plant.physics" "$f/plant.lock" plant.ruap
ruat workbench physical-project-feedback-pack plant.ruap "$f/controller.graph" "$f/feedback.lock" pi.ruaf
ruat workbench physical-project-feedback-run pi.ruaf > pi.csv
```
Packing succeeds with 0. A successful synthetic run returns 3; a failed run returns 2 without partial CSV. Only this explicitly tagged profile extends the ordinary RC CSV by `sampled_error_V,sampled_p_V,sampled_integral_V`; they are the actual held graph output slots, not reconstructed values. The physical current/voltage can evolve while the three controller outputs hold.

The [frozen acceptance](../validation/fixtures/g3_sampled_pi/CONTRACT.md) fixes independently closed continuous/exact and discrete BE references for basic PI, pure I, reversed sensor with signed gains, and reversed drive with Ki=0/bias ≠0. [Replay](../validation/check_sampled_pi.py) checks every row and tick on three grids. On 5,388 rows across 12 runs (108 ticks) discrete peak voltage deviation across control/state ports was 3.34e−16 V, integral recursion residual ≤2.78e−17 V. Finest continuous-reference state and command deviations were 0.0828 mV and 0.131 mV; instantaneous state jumps were zero. Thirty-four rejections include cloned/mismatched parameters, fallback solvers, wrong integral order/rate/gain unit, added clipping or bypassed memory, incompatible plant, and non-finite integral-rate computation. Synthetic Linux verification only.
