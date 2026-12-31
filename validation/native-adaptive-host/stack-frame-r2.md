# Actual Debug stack prologues, R1 and R2
Measured with nm -C --defined-only and objdump -d of actual test ELF
native_adaptive_host_public_v-232466dd8efaa540. R1 numeric prologues were
observed before rebuild (tool outputs contemporaneous, not an archived R1
ELF). R2 raw prologue output and exact ELF SHA/build ID are adjacent.
Fixed allocation instructions only, excluding return address/pushes,
dynamic calls, threading runtime etc. No claim of peak total stack or RSS.

function | R1 bytes | R2 bytes
controller advance | 535912 | 42552 + 58424 = 100976 (outer+inner simultaneously)
controller paid Choice | 301080 | 7544
controller paid Grid | 300952 | 7400
controller paid Plan | 300872 | 7320
controller paid Start | 300760 | 7240
controller decide | 178696 | 2696
controller validate_start | 98584 | 1784
host advance_and_emit | 166920 | 58904
host top run | 106968 | 91416
host initial_and_begin | 87080 | 75064
host emit_state | 12936 | 5048
N3a trial | 307000 | 307000
N3a lower_step | 91360 | 91360

Representative simultaneously active controller+host advance+top fixed
prologues total 809800 -> 251296 bytes = -558504 bytes (69.0%).
This is not a summed complete actual call stack. Default 2MiB test threads
pass actual R2 V6/R7/private1. 1MiB Debug diagnostic still overflows; no
universally small stack claim. No product/source edits, no compiler invoked
by E for this measurement.
