# Rebuilding a feedback project when all you have is its result

If the original source directory has been lost, a checked result still contains the original authored inputs. Extract exact bytes through the native CLI instead of guessing a database revision from the waveform. No additional source, script interpreter, network or GUI is needed.

```text
ruat workbench physical-project-feedback-extract SEALED.ruaf ROLE NEW_FILE EXPECTED_RESULT_ID
ruat workbench physical-project-feedback-extract FINAL.ruac ROLE NEW_FILE EXPECTED_RESULT_ID EXPECTED_REFERENCE_SHA256
```

Supply identifiers from your handoff record. A sealed v3 result requires its result ID. A comparison requires both that result ID and the expected hash of the complete independent reference. Archives are replayed against the simulation inputs before any bytes are returned. A comparison also rechecks the actual reference and its saved verdict. The command writes one explicitly named, previously nonexistent file. It does not follow an archived path, execute workspace history or modify the source archive.

| File | Available roles |
|---|---|
| Either | `source-project`, `selection`, `workspace`, `native-run-metadata`, `locked-plant`, `physical-database`, `native-physics`, `physical-bindings`, `native-controller`, `closed-loop-bindings` |
| Comparison only | `sealed-result`, `independent-reference`, `original-reference`, `reference-waves`, `reference-evidence` |

The complete controller binding contains its original controller database. A workspace alone does not preserve channel units, and recovering only a parameter table does not preserve its terminal-to-revision bindings. Keep the complete source, selection and reference for a reproducible handoff. Extracting a complete project or reference can expose all the original parameters and source evidence: select only the role the recipient should see.

**Exit codes are inherited.** Extraction writes the requested asset and returns 3 for unchecked original simulation, 0 for successful numerical comparison, or 1 for completed numerical discrepancy. Exit 2 means no valid extraction; an existing target stays unchanged. V2 has no trusted result identifier and is refused by this operation; its previous reporting/export commands still work. A hash is not proof of authorship or physical approval.

## Smallest independent handoff

Example commands below start with just a numerical-pass `delivered.ruac` plus `R` and `F` provided independently. Outputs must be new.

```sh
ruat workbench physical-project-feedback-extract delivered.ruac source-project source.ruaf "$R" "$F"
ruat workbench physical-project-feedback-extract delivered.ruac selection selected.view "$R" "$F"
ruat workbench physical-project-feedback-extract delivered.ruac independent-reference expected.ruaref "$R" "$F"
ruat workbench physical-project-feedback-seal source.ruaf selected.view rebuilt.ruaf
# Previous command returns 3, indicating an unchecked simulation, not an error.
ruat workbench physical-project-feedback-compare rebuilt.ruaf "$R" expected.ruaref "$F" rebuilt.ruac
cmp rebuilt.ruac delivered.ruac
```

For a component-level rebuild, recover the physical database, deck and bindings and pass them to `physical-project-pack-mixed`. Recover the original controller and closed-loop bindings, then pass them and the rebuilt plant to `physical-project-feedback-pack`. Both storage and directed bindings must survive the round trip. The offline tests reconstruct four synthetic v8–11 cases and a deliberately discrepant case, including raw numerical reference bytes. A separate pair changes the source record revision and ledger text only: waveforms match, but the identities and recovered provenance do not.
