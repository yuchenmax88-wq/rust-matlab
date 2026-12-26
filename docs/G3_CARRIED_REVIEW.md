# A portable project with review evidence

A normal `ruat-workbench 1` contains the selected records and their declared reviews. On its own it cannot tell whether a four-column local declaration or a content-bound decision produced them. **No v1 archive is upgraded on read, simulation or Save As.**

To carry evidence, first perform the [strict review](G3_REVIEW_SUBJECTS.md). Keep its exact native JSON output in UTF-8, not reformatted. Store a separate copy of that original receipt with the receiving reviewer.

```sh
ruat db review pending.tsv decisions.tsv reviewed.tsv --require-pin > receipt.json
ruat pack reviewed.tsv model.ruat locked.ruat input=Supply@2 board=Filter@8
ruat workbench pack locked.ruat checked.ruaw \
  --review-decisions decisions.tsv --review-receipt receipt.json
ruat workbench inspect checked.ruaw
ruat workbench review-check checked.ruaw /independent-copy/receipt.json
```

Providing both assets creates **ruat-workbench 2**. Each open replays the original strict decision logic against a private pending projection of the *actual selected rows*. The replay must produce the current selected database, including its reviewer/evidence text, and the carried native receipt. There is no second hash implementation or solver. File inspection reports coverage: “1 of 2” means one selected record matches the carried review, not that every selected record is approved or that any simulation is accurate.

- The receiving command compares against an independently kept expected receipt; a v1 archive or a self-consistent archive made for a different receipt fails. Without an outside expectation, a newly authored consistent file cannot be distinguished from an intended file. A held receipt checks its covered records, not the whole project. In the regression a separately authored project kept the identical reviewed Filter row but replaced the uncovered 5 V supply with 6 V. The receipt correctly matched the filter, while the numerical check failed. Neither workflow authenticates a reviewer.
- All decisions in the supplied batch must concern selected, audited records in this project. Imported extra rows, rejected parts that cannot be bound, partial decision/receipt pairs, missing records and changed source, operating conditions or audit fail. Do not embed another project's whole batch or silently truncate a receipt. Make an appropriately scoped decision at review time.
- `workbench save-as` retains the evidence; a harmless model edit or detachment of a waveform reference does not discard it. To change a covered record, first choose explicitly to create a new unbound copy using `ruat workbench detach-review original.ruaw new-v1.ruaw`. This drops only the decision/receipt assets: the original, ordinary stored data, declared review, workspace and waveform reference remain intact. A new strict claim requires new review evidence.
- Reopen, resume saved variables, and run ordinary native grid/sweep or waveforms offline. This candidate validates the Linux CLI, not a Windows GUI. The classic Windows science client still recognises only v1. The new [native science-v2 and offline read-only route](G3_OFFLINE_REVIEW.md) is distinct from that Windows client.
- A native receipt is the exact compact C24 JSON output, with at most one optional LF or CRLF terminator. A pretty-printed or reserialized JSON document is not a native receipt. The two new roles are versioned; a v1 file carrying them or a v2 file missing them is invalid.

The synthetic regression reopens two RC circuits that share `Filter@8` but differ in value, source and temperature conditions. Each is compared with its own receipt and 501 independent closed-form sample points; the mismatched operating point still fails its old numerical point check. A second batch covers two selected records at once. See the [file contract](../validation/fixtures/g3_project_review_carry/FORMAT.md).
