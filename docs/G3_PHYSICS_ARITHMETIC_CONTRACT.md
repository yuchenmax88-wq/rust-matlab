# Explicit arithmetic for new native physical projects (scoped v3)

A newly authored native physical text project should use the explicit v3 declaration:

    ruat-physics 3
    arithmetic canonical-npn-expm1-fma-v1
    time 0.01 s 0.03 s
    ground G
    node N
    current Feed G N 1 A
    resistor R N G 1 ohm

This profile names the bounded canonical **unified Ebers-Moll NPN forward/reverse expm1** calculation, with binary64 round-to-nearest-even fused operations. It is not a universal correctly-rounded transcendental library. The derivative exp, initial ln, diode, sine and other native operations still depend on the platform implementation. Original electrical equations, structure, limits and work/certification accounting remain. No alternative solver is automatically selected. A true REFUTED or UNPROVEN correction remains a refusal, with no published result.

Native authoring:

    ruat physics NEW-V3.physics NEW_RESULTS
    ruat workbench physical-project-pack-mixed-v3 DATABASE.tsv NEW-V3.physics BINDINGS-V4 NEW.ruap
    ruat workbench physical-project-inspect NEW.ruap
    ruat workbench physical-project-run NEW.ruap NEW_RESULTS

A v4 binding has its existing oriented topology, records and exact revisions plus:

    ruat-mixed-bindings 4
    profile native-oriented-scalars
    solver native-unified-default
    arithmetic canonical-npn-expm1-fma-v1

For physical through-current meters use the existing native-oriented-with-meters profile and exact oriented meter declarations. The old typed record/units/topology validation still applies; missing, wrong or incompatible declarations are refused. The v3 physical wrapper retains database bytes, physical source, bindings and declared lineage. Content IDs are domain-separated SHA-256 over raw source and complete lock bytes, not a claim that an author is authenticated. The old v2 parser/lock and legacy sampled-feedback paths do not implicitly read or migrate v3.

## Existing projects and historical evidence

Existing v1/v2 decks still select the platform-native historical arithmetic family. Running these decks is an unchecked calculation in the current engine, not a promise of identical historical platform results. FMA/rounding conformance repairs do not imply that old incorrect host-specific results can be reconstructed. Original sealed historical results and externally retained pins remain strict; a mismatch does not justify retrying another arithmetic until one happens to match. If the original environment is unavailable, its historical calculation may not be replayable bit-for-bit. Viewing old result bytes is distinct from re-solving or verifying them.

Explicit input-only migration chooses a new destination:

    ruat workbench physical-project-migrate-v3 OLD-V2.ruap NEW-V3.ruap

The operation checks the original locked typed source and revisions, retains the database bytes, declares the scoped v3 arithmetic/new lock and records the predecessor content identity. It does not replay, copy, upgrade or attest old numerical evidence. New author/lineage statements are not authenticated. Source or bindings already at their original limits may refuse migration when the added declaration does not fit; no limit is raised and no old file is modified. Current legacy sampled-feedback, desktop or exchange paths unable to carry the v3 declaration must refuse rather than silently downgrade. No claim of new graphical authoring compatibility.

## New result content receipt

A successful v3 run uses the existing new-only result directory transaction with waveforms.csv, audit.csv, receipt.json and result.json as final member marker. All staged members are completed before linking; on an ordinary failure only this invocation's linked/staged members are cleaned. This does not promise directory-level atomic visibility, power-loss durability or crash recovery. The receipt binds exact bytes and lengths of result, audit and waveform files; the result metadata identifies the source, selected backend and arithmetic scope, and locked project identity where applicable. The old v1/v2 three-member publication is unchanged.

    ruat workbench physical-project-result-check NEW_RESULTS EXPECTED_ID

EXPECTED_ID should be retained independently from the result being checked. The read-only command recalculates the three exact artifact hashes, fixed generated v3 scope header and receipt, checks the externally supplied identity, and returns unchecked with executed=false, author_authenticated=false, semantic_validated=false. It does not parse arbitrary JSON numerical bodies, solve equations, validate physical values, establish author identity or authenticate how a supplied pin was obtained. Self-consistent arbitrary fabricated content with its own freshly computed pin is not an independent reference. Any change relative to a trusted externally retained expected identity is refused; no pin is silently rewritten. Receipt hashing is bounded by the existing 64MiB waveform and 24MiB audit budgets, with temporary memory needed by the existing SHA-256 implementation; none of this constitutes unbounded-data or runtime-performance guarantees.

This is an explicitly scoped native physical arithmetic contract, not full cross-platform historical replay or MATLAB/Simscape compatibility.
