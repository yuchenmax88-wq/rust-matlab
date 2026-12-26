# Editing a locked workbench project without changing what was reviewed

An engineering workbench can contain a self-contained equation model, selected database rows, an optional saved script workspace, and a fixed external reference. Before this change, replacing the model source could change a reviewed resistance from 1,000 Ω to 1,500 Ω **under the same Filter@7 key** and keep the reviewer and evidence of the 1,000 Ω value. An edit of that same source could silently drop the three saved variables of the embedded workspace. Both were reproduced with the native file command. Source edits now check their proposed state against the project being edited.

| Intent | Native operation and outcome |
|---|---|
| Keep the project exactly as supplied | Save As or save identical model text. All assets, including the reference, remain. |
| Change a stored value, its unit, source, applicable conditions, or audit | Keep the original. Bind a distinct revision, e.g. `board=Filter@8`. An unknown record must be **pending** in an ordinary model edit, with no reviewer copied. For an existing device identity, the field names and physical quantity types stay compatible. |
| Use a different revision the original snapshot already contains | Rebind the relevant slots without changing either row. Their own stored audit information remains attached to the right revision. |
| Adopt a version reviewed separately | Import a new pending row, record the decision explicitly with `db review`, then use `pack` to create a separate snapshot from the reviewed database. |
| Edit a document with a fixed external reference | `workbench save-edit original.ruaw revised.ruaw --detach-reference < revised-model.ruat` explicitly detaches that reference and its evidence. Existing **model point checks still run**. A stale failing check is not “unchecked” or a successful run. |
| Work on saved script variables | Use the [native workspace workflow](G3_UNIFIED_ENGINEERING_WORKSPACE.md), then explicitly pack a new project to adopt a different embedded workspace. Model editing must not discard or replace embedded variables or recorded history. An externally attached workspace continues to travel as its original asset. |

For a local, independently made decision the existing commands are below. For a decision transferred from another project or workstation, use the [content-bound review handoff](G3_REVIEW_SUBJECTS.md), not a four-column decision.

```text
ruat db import database.tsv pending-row.tsv next.tsv
ruat db review next.tsv decision.tsv reviewed.tsv
ruat pack reviewed.tsv model.ruat selected.ruat input=Supply@2 board=Filter@8
ruat workbench pack selected.ruat separate.ruaw
```

The original and proposed shared rows are compared after parsing: database row order, outer line endings and absent versus empty optional audit columns do not change the record. Authored values, unit spellings and full device fields are not rounded or normalized away. This guard checks lineage **against the open project's selected rows**. It does not make standalone files authentic, certify a reviewer's identity, or keep a global registry of all revisions ever used. Checking a draft does not grant permission to overwrite a project.

## Reproducing the synthetic acceptance case

The chain uses the C22 handed project in each workspace layout. Generate its independent analytic reference with:

```sh
python3 validation/fixtures/g3_locked_revision_edits/oracle.py reference.json
python3 validation/check_locked_revision_edits.py /path/to/ruat c22-handed-fixtures reference.json fresh-output
```

The two synthetic RC designs have the same 5 V step and 1 µF capacitance; only R changes. On 501 samples per operating point, both builds and both workspace layouts agree with an independently evaluated 70-digit closed-form solution. The old 1 kΩ point check correctly fails when used against the 1.5 kΩ simulation. Deliberately removing that check and detaching the external reference gives exit 3 (unchecked), not a pass. The original archive stays byte-identical throughout. Rejected edits produce no output archive.
