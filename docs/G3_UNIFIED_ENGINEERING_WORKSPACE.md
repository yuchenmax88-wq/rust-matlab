# Use the saved workspace and pinned model from the same engineering project

An existing `ruat-workbench 1` file containing a version-locked `ruat 2` equation can now be passed directly to `grid` and `sweep`. A validated workbench file with a saved numeric workspace can be passed directly to `resume`. There is no new format and no feedback-specific entry point. Use the file header, not a filename extension, to identify the archive.

| Operation | What happens |
|---|---|
| `ruat resume FILE.ruaw` | Lists saved values. Never runs past commands. |
| `ruat resume FILE.ruaw NEW.m NEW_DIR` | Runs only this explicitly supplied RUAT script in a copy of the saved workspace. The output directory must not exist. |
| `ruat grid FILE.ruaw 'board.R:ohm=@Raxis' 'board.C:F=@Caxis'` | Uses the archive's own validated model, exact database revisions, and archived numeric vectors. The rightmost axis varies fastest. Numbers in a workspace have no implicit units: put the unit on each axis. |
| `ruat sweep FILE.ruaw board.R ohm VECTOR.csv` | Reads one explicitly supplied numeric vector, matching the established sweep interface. |
| `ruat workbench run FILE.ruaw NEW_DIR` | Runs the original operating point with its original checks and attached reference. These do not validate the separate parameter grid. |

A workbench envelope supports either the locked model's embedded workspace or a single outer workspace asset, not both. The same validation runs before exposing either the model or the variables, including the reference/evidence pair and any recognized typed hierarchical canvas; legacy opaque canvases remain opaque. A signal graph with an attached workspace can use `resume`; it is not a versioned equation and cannot use a database-parameter grid. A legacy equation with its catalog can similarly supply its attached workspace but does not acquire a revision-lock scan. Changing a scan value does not edit a database record, create a reviewed revision, or change the source archive. A successful grid or sweep operation still reports numerical status `unchecked`.

## Reproducible RC path

Start with the bundled synthetic fixture `validation/fixtures/g3_unified_engineering`. From that directory on Linux, using a built `ruat` on PATH:

```sh
ruat calc prepare.m script-output grid.csv
ruat pack database.tsv model.ruat pinned.ruat input=Supply@2 board=Filter@7
ruat workbench pack pinned.ruat experiment.ruaw --workspace script-output/workspace.ruws
ruat grid experiment.ruaw 'board.R:ohm=@Raxis' 'board.C:F=@Caxis'
ruat resume experiment.ruaw resume.m derived-output
ruat workbench run experiment.ruaw baseline
ruat scatter "$PWD/baseline/waveforms.csv" comma header 1 2 s V
```

The one `experiment.ruaw` file suffices after removing the original parameter table, script, data CSV and folders; only supply a new script if another calculation is desired. Grid values apply to separate cases, not to the baseline plotted by the final two commands. A script can also be prepared separately and embedded via `ruat pack ... --workspace FILE.ruws`, with identical behavior. The acceptance fixture compares every sample in the baseline and every pair of grid endpoints against an independently evaluated 70-digit continuous RC formula. Its audit text is synthetic, not proof of author identity or performance on real devices.

Invalid input or an invalid new script is rejected before an export directory is created. If an ordinary I/O write error occurs during workspace export, RUAT attempts to remove only that invocation's created files and the new directory; cleanup failures are explicitly reported. The directory may be visible during the export. No atomic directory publication across power loss is promised.
