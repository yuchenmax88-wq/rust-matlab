# Independent native persistent REPL R2 precommit supplement

Sole approved R2 lifetime amendment: 677948d0297de69d7db7d3a380b7a1df1e88c3be0da4b8b65b93583b7dab8b21. The original V22/102 primary case set and generator are unchanged. This separate source-free one-session/7-record fixture checks the new distinction: after two rebindings of Y in one request, actual accepted two numerical allocations produce transient peak 24 bytes, but the intermediate dead register's Arc is dropped before actual measured precommit, leaving A + final Y = 16 bytes/two owners. Exact scalar 1×2×3=6, cumulative work 11 after import and two scale calls, payload 8; :get adds one work, :clear releases owners without resetting counters. No product code was observed to derive expectations.

Install this directory under the primary validation/native-session/dead-ssa. The supplemental runner reuses the original unchanged primary runner/serializer and verifies exact peak on every success response.

```sh
python -B validation/native-session/dead-ssa/reference.py
python -B validation/native-session/dead-ssa/run.py PATH_TO_ACTUAL_RUAT
```

Preregistered only until exact current official persistent REPL ELF is available.
