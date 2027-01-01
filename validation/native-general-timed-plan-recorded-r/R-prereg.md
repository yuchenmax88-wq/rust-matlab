# N6a7c independent R preregistration (not run)
Parent main 93101c51e74d0e6d6c20b891fed84a4af8f5ffd6 tree 5f27006fd355d888f66ead729353fad74e8e574b.
Frozen E SHA256 9a0bde4c0dd39ddb366279fddeecee5b2c3bcd70079c499dde8f1d0cf9a65eb3; exact API supplement SHA a16df9a1d06345c02ba64a3243b21c05996bdf16d97d29972c9de96f1bfdcd86.
Actual N6a7b producer archive SHA256 5ade1fa4911e42ee3cf79d50c9d052dc7ace79b07ea2dbeb2ee9e1e50dfbf048 (unmodified small raw extracted; SHA manifest). No new producer output, no builds or product edits.
 
## Integrate
Copy tests/ and validation/ into actual E candidate. Mount private/n6a7c_resource.rs as child module of actual general.rs (e.g. `#[cfg(test)] mod n6a7c_resource;` with file in general/). Resolve only actual implementation naming differences for private aliases and role progress types; no weakened assertions. Test snapshots require semantic equality for GeneralExtra and proof summary, actual output_work and all core fields. If E adds any explicit active direction-count/extra field, include it in same_core. Add independent exact new GENERAL_PARSE_DATA phase maximum after reading implementation, with no duplicate buffer/extra or artificial unreferenced receipt. The public tests independently mirror exact schema6/7 field layouts and all three old role formulas. General delivery role exact, shared frame/stream parse scratch exact delta; explicit typed wrapper in stream. Compare General parse-extra maximum to named concrete parsing phase formulas from actual production, not observed numeric slack.
 
Rust formatting / clippy checks may require mechanical formatting, no behavior change. Private direct core tests use same generic parser and single assembler that public wrappers invoke, not replay decoder receipts or another parser. Success/failure raw, late closing/trailing syntax, genuine skip/duplicate details, all callback boundaries (consumer refusal, cancel after callback, same callback sets flag+refuses), byte chunk fragmentation, sticky malformed frame/partial input cap/cancellation/incomplete EOF/full frame extent/trailing after end, actual stage snapshots. Exact cap one-short at full-offer and prefix+partial byte cuts. No cloned product source or heavy raw persisted.
 
## True scale gate
After debug/O3 unit test build, pipe published raw directly to actual unit test executable (or via cargo test with stdin inherited; exact unit filter name may include module path):
 
```sh
set -o pipefail
for idx in 0 50000 99999; do
  tar xOzf /path/to/schema8-actual-raw.tar.gz ./scale-0-100000.ndjson |
    NV_N6A7C_INDEX=$idx /path/to/actual/unit-test-executable n6a7c_r_true_100k_stream_no_dom --ignored --nocapture
done
```
 
Full raw member exactly 34,278,242 bytes, 12,514 frames. 400,000 validated observation records, only 4 selected Points each run; bounded 8191-byte caller chunks and one actual decoder 4096 accumulator. No DOM or full output storage. Run at standard Debug 2MiB and O3; direct 1MiB only existing applicable gate. Do not increase stack size. If fixture-only stack exceeds standard, split helpers with noinline and preserve every case, not the product stack policy.
