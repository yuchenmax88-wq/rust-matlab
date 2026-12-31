# Native VCCS physical acceptance, independent synthetic verification

Authoritative original input model and Fraction oracle are in verify_vccs_full.py and fixtures/reference.json. All eight authored circuits have binary NVMNA001 and human-editable SI text carriers; exact data are synthetic and safe for public reuse. The oracle independently computes output-only KCL, signed net ideal source delivery (independent + controlled), resistor and capacitor power, physical energy and BDF2 discrete and fixed-grid G terms. It never supplies future solved values to the CLI. Direct API tests intentionally separate true current-predictor trajectory from explicit independently adequate candidates on the same genuine accepted histories.

**Historical N2d6a boundary:** the R1 and R2 actual candidate CLI genuinely refuses unequal and signed changing-rail BDF2 at ordinal2 after two accepted states. The actual shared exact-original GMRES defect refinement refuses MeritNotStrictlyImproved (not VCCS physical audit). Neither case is a full current-predictor CLI success. The independent direct diagnostic ran the same real Initial→BE histories, observed typed refusal and then explicitly supplied the analytically adequate t2 candidate under unchanged policy; actual physical audit/accepted state/energy succeeded with no correction direction. This is not a hidden CLI fallback. The original full-success demand is preserved as verify_vccs_full.py and must be re-run after the generic correction blocker is addressed; it is intentionally not this stage's required green CI gate.

The historical bounded regression verify_vccs_bounded.py now explicitly selects --original-defect and requires both actual diagnostics and four exact typed no-footer failure prefixes (two carriers each), independently scores every accepted prefix observation and physical/energy quantity, and checks the genuine raw prefix SHA recorded by the first R1 diagnostic. Output summary marks those cases UNRESOLVED_CURRENT_PREDICTOR_DEFECT and full_cli_pass=False. All other cases retain the original expectations. Do not interpret this bounded regression pass as full changing-rail or general BDF2 support.

Current scope includes actual positive loaded RC Initial/BE/fixed-BDF2 with independent unloaded rail; signed absorption Initial/BE accepted; non-ground differential controls/output, overlapping sense/output and signed-zero gain; true unsupported diode and malformed equal sense. Actual direct 100,000 connected output nodes plus rail, 400,000 source records, 200,002 unknowns, real wide control column and chain; independent equilibrium reference five actual accepted states, full values and actual physical receipts. Does not imply high-scale changing rail or general performance advantage. Actual synthetic deck generated procedurally in runner temp; no giant input/recording committed. 

## Actual commands (existing release CLI and library)

Use normal public library tests and explicit optimized scale test:
 
    cargo test --locked --offline --test native_vccs_direct_public
    cargo test --release --locked --offline --test native_vccs_direct_public -- --ignored undriven_wide100k_equilibrium --nocapture
    cargo test --release --locked --offline --test native_vccs_changing_rail_diagnostic_public -- --nocapture > "$RUNNER_TEMP/vccs-isolation.log"
    python -B validation/native-vccs-physical/verify_vccs_bounded.py target/release/ruat --logs "$RUNNER_TEMP/vccs-bounded" --isolation-log "$RUNNER_TEMP/vccs-isolation.log" --scale range

The bounded CLI scale range covers the last output node, unloaded sensing rail, actual V-source current and first C current; all five real states. The explicit direct optimized test checks every value, all 1,000,010 across the five accepted states. Optional actual CLI --scale all independently verifies every C/V value through the genuine producer; its ~86MB NDJSON output stays temporary. Use --scale none for small development test. 
Following the N2d6b real generic correction and N2d6c default migration, the default profile is independently checked by the original full-demand gate:
 
    python -B validation/native-vccs-physical/verify_vccs_full.py target/release/ruat --logs "$RUNNER_TEMP/vccs-full" --scale range
 
Do not silently adjust original mathematical expectations or loosen physical KCL/storage/energy thresholds. The bounded refusal expectations are retained only under the explicit original diagnostic comparator, never as the default numerical scope. No adaptive LTE/event, diode physical, MATLAB parity, unrestricted resource or speed claim.

N2d9 direct-only extension: canonical diode physical evaluation is separately admitted in the native API; wire hosts explicitly refuse tag6 at Source/WireUnsupportedKind before output. No-diode comparisons remain frozen. This does not claim diode file transport.

N2d10: diode-aware truthful raw/selected output is now explicitly admitted. Historical direct-only wire refusal is no longer a current requirement; original no-diode exact checks remain, and the actual diode count/physical fields and acceptance now have their own independent checks.
