# Carrying a database review decision between workstations

Two project databases may both contain a pending `Filter@8`. That name alone does not say which value, unit, origin or operating conditions a reviewer inspected. In the synthetic regression one row is a 1 kΩ filter at 20 °C; the other is 1.5 kΩ at 30 °C with a different source. A four-column decision written for the first row can be applied to the second by the legacy command. At 5 ms the two native simulations yield **4.96631 V** and **4.82163 V**, despite displaying the same reviewer and evidence if the legacy decision is reused.

## A content-bound handoff

1. On the copy being reviewed, read the pending row **and its pin together**:
   `ruat db inspect pending.tsv Filter@8 --review-target`.
   Examine `authored_value`, `authored_unit`, source, conditions and the component record. Use the `target_sha256_v1` from that inspection, not a freshly derived hash from the receiving database.
2. Save a UTF-8, tab-separated decision. Required column names in order:
   `record`, `target_sha256_v1`, `decision`, `reviewer`, `evidence`. Use `reviewed` or `rejected`; both require a reviewer and an evidence description.
3. Apply **only the pinned form** on the receiving copy:
   `ruat db review receiving.tsv decisions.tsv new-reviewed.tsv --require-pin`.
   On success, stdout contains a JSON receipt with each matched record, original pin, decision, reviewer and evidence. A mismatched or malformed pin, missing row, duplicate decision, wrong pending status, four-column or mixed-width batch invalidates the batch before creating the output database.
4. Keep the inspection, decision and successful receipt with the relevant engineering evidence. The ordinary database and project formats are unchanged. Reopening a reviewed database **alone** cannot tell whether its declaration was deposited locally or via a matched pin. The receipt is a record of a content match, not a signature or proof of who wrote the decision.

To preserve the decision and native receipt in the same engineering file, explicitly [pack a reviewed workbench](G3_CARRIED_REVIEW.md).

The old `db review DB DECISIONS OUT` still uses its original four columns and unchanged output, for a local declaration against the database at hand. **Do not transfer a four-column decision between projects as evidence of what was inspected.** Neither workflow changes an independent waveform verdict, and an explicitly rejected record remains ineligible for model binding.

## Reproducible fingerprint

SHA-256 input begins with the ASCII domain `ruat.database.pending-record.v1` followed by a NUL byte. Concatenate seven fields in this fixed order: ID, canonical decimal revision, authored value/device field string, authored unit/device tag, literally `pending`, source, applicable conditions. Each field is its UTF-8 **byte length** as a big-endian unsigned 64-bit value followed by its exact UTF-8 bytes. Output is 64 lowercase hexadecimal digits. Record `pending` has no reviewer/evidence fields. Unit spellings, number spellings and unused component fields affect the pin. Database row order, unrelated records, BOM, newline convention and empty optional audit columns do not. A different row with a newly computed matching pin can legitimately be processed; that does **not** establish that the purported reviewer authorized it.

The validator `validation/check_db_review_targets.py` compares independent Python `hashlib` results, successful and rejected batches and two native RC results against 70-digit analytical reference points. These are synthetic examples, not measured materials or authenticated approvals.
