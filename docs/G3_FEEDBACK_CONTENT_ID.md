# Portable feedback result: v3 content identity

The v3 result encloses the **exact** ordinary v2 result and a versioned SHA-256 content manifest. The v2 result still holds the original source, including its native database, graph, model, binding revisions and numeric result. The optional expected ID is useful when you saved one separately or received it from a source you trust. A file matching its own manifest does **not** prove authorship, peer review or physical accuracy.

## Workflow

```sh
f=validation/fixtures/g3_result_identity
ruat workbench physical-project-feedback-seal "$f/linear.ruaf" "$f/linear.view" results.ruaf
ruat workbench physical-project-feedback-id results.ruaf
# EXPECTED_ID here must be the 64 lowercase hexadecimal characters saved separately.
ruat workbench physical-project-feedback-check-pin results.ruaf "$EXPECTED_ID"
ruat workbench physical-project-feedback-workspace results.ruaf new.ruws "$EXPECTED_ID"
ruat workbench physical-project-feedback-waves results.ruaf new.csv "$EXPECTED_ID"
ruat workbench physical-project-feedback-report results.ruaf "$EXPECTED_ID"
```

All four result operations still return **3** after successful **unchecked** native computation (including a matching external ID). Do not turn the ID check into a physical pass. A failure returns **2** and does not write a destination. Optional pin comparison and export use the same acquired bytes, not two separate file reads. Omitting the pin permits any internally consistent, replayable engineering result. Output directories/files are not overwritten. Giving someone the capsule gives them the full original project and locked database; publish only synthetic inputs that are yours to distribute.

## Canonical manifest v1

The outer header is `ruat-sampled-feedback 3`. It contains strict CRC-framed `result-v2` and `content-manifest` fields, in that order. The original CRC framing is retained as transport error detection; legacy v2 does not gain a SHA-256 identity. Standalone v1 remains the source-only format. Old readers explicitly reject v3. The canonical manifest starts with `ruat-result-content 1` and `algorithm SHA-256`, each terminated by LF. Each following record contains `KEY BYTE_LENGTH LOWERCASE_HASH` and LF. The fixed-order keys are:

1. `algorithm-contract` (declared integration/clock/projection/workspace/report protocol: not the executable, Rust compiler, OS or a build attestation);
2. `status` (complete, numerical status unchecked, no independent reference attached);
3. `source-project`, `locked-plant`, `physical-database`, `native-physics`, `physical-bindings`, `graph`, `feedback-bindings`;
4. `selection`, `native-run`, `workspace`, `complete-v2-result`.

Each hash is standard SHA-256 over the bytes: ASCII `RUAT-CONTENT-FIELD`, NUL, ASCII `v1`, NUL, **unsigned 64-bit big-endian** key length, exact key bytes, unsigned 64-bit big-endian payload length, exact payload bytes. Compute the same tagged digest with key `manifest` over all preceding manifest bytes; append `identity HEX` + LF, where HEX is that value. It is not the untagged SHA of the archive. Text is not normalized. A legal, reproducible re-encoding of the identical fields gives the same ID; a different legitimate source or selection is a **different** result even when numerical answers agree. Verification recalculates the full manifest, checks a supplied pin if present, and replays the source before reporting/export. Numerical replay is still same-engine, exact-byte replay under the earlier C18 limitations.

The SHA function and its pre-existing vectors were moved unchanged (except function visibility) from the independent SLX adapter into `ruat::content_digest`. That adapter already depended on RUAT; the dependency direction was not reversed. No dependency or network access was added to the computational crate, WASM or desktop sources; the isolated exchange decompression libraries stay isolated. Known-answer tests and Python hashlib check functionality/interoperability. A local match is not a third-party validation or signature.

## Scope and evidence

Four pre-existing, synthetic nontrivial native runs are checked: v8 reverse-oriented **three sensors and three actuators**, v9 nonlinear diodes, v10 two scheduled switches, and v11 multi-rate held ports. Together: 1,034 physical time samples and 10,597 selected scalar channel values. The native Workspace, exported Waveforms and native report of each valid v3 remain byte-identical to their v2 counterparts. Independent state-space/BE numerical references are distinct from digest/replay checks. The strict SLX source gate can run offline; six specialized positive-carrier/boundary tests still require their separately authenticated synthetic carrier, which is not bundled here. No Windows, MATLAB, genuine-carrier certification or GUI claim.
