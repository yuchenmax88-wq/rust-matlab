# Actual optimized release proof

The compact score covers the 95 real CLI invocations, while the compressed
full score includes their actual successful receipts and typed diagnostics.
The raw manifest covers every actual source, input, stdout, stderr and
output file. Six scale receipts and representative small raw files are
included. The independent fixture scorer regenerates large inputs and
checks all raw output bytes, not merely the receipt. Exact hashes verify
those payloads without embedding the full large carriers in the repository.
