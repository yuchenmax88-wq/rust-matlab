# FIG R2024b Windows v7 passive single-line XY extraction

This is a separate **explicit** carrier adapter, not an extension that runs
automatically when the dependency-free v6 adapter refuses an input. The old
adapter keeps its original build/CLI and physical source-span schema.
The companion shares its dependency-free tagged semantic validator and uses
only the locked exchange-layer bounded zlib decoder (miniz_oxide / adler2).
A verified local registry cache is needed to build this companion offline;
the built program performs no network access and does not require MATLAB.

```
cargo build --manifest-path exchange/fig-r2024b-v7/Cargo.toml --locked --offline --release
exchange/fig-r2024b-v7/target/release/ruat-fig-r2024b-v7 project-xy --profile r2024b-windows-v7-passive-v1 --stdin < figure.fig
```

The supported profile has **exactly four** native MATLAB Level 5 compressed
members, with the actual v7 unpadded physical framing and source subsystem
pointer. Each member is strictly one exact checksum-validated zlib stream
containing exactly one tagged matrix. No conversion into a fabricated
uncompressed v6 file is used. Input and combined expanded member data are
each at most 1 MiB; the shared zlib helper additionally bounds the per-member
expansion ratio (64), decoder calls, logical work and allocation. Its measured
ledger reports packed bytes, actual produced/consumed bytes, accepted decoded
bytes, cumulative scratch reservation and bounded decoder-buffer peak. These
are not process RSS/CPU guarantees and exclude the semantic/digest layer.

The separately validated R2024b graph comprises 22 closed graphical roles
(including observed chart.primitive.Line and BoxFrame), exact class/property
sets, reference and slot ownership, inactive empty pools, strictly typed
metadata, and one real finite width-four X/Y line. Unknown fields/classes,
data-variable sources, unsupported shapes and any unproved aliases are refused.
The original v6 profile still refuses every serialized callback (apart from
known non-callback mode keys). The new explicitly selected v7 profile permits
only the exact witnessed Figure property CloseRequestFcn_IS, char [1,8],
miUTF8 bytes "closereq", as a fixed inert field. All other callback fields,
types, lengths, encodings, payload variants, duplicate keys and wrong owners
are refused. **No callback is evaluated, no graphics object is instantiated,
no file is opened through a model reference, and no image is rendered.** This
is XY extraction, not arbitrary FIG compatibility or editable graphics import.

On success, stdout is exactly one JSON line using schema
ruat.fig.xy.v7.bits/1. It includes:
- full unchanged input SHA-256, four original packed spans and their
  hashes, four expanded sizes and hashes;
- the selected 1-based decoded member number and two half-open coordinate
  spans **within that decoded member**, not source-file byte offsets;
- four ordered binary64 pairs as 16 lowercase hex digits per word;
- shared decoder logical ledger and explicit false execution/render flags.

The hashes establish content identity, not origin signatures. Failed or
unknown input exits 2 with stderr diagnostic and no stdout. The parser never
writes files. The underlying low-level shared decoded-parts semantic validation
API alone cannot prove original compressed transport; only this companion
performs and binds all stages.

The two genuine MATLAB R2024b Windows synthetic source files and supporting
metadata are private and not distributed. To replay the original carrier
tests, externally authenticate both sources, set RUAT_FIG_V7_A, RUAT_FIG_V7_B
and their independently pinned RUAT_FIG_V7_A_SHA256 / RUAT_FIG_V7_B_SHA256;
then run:

```
cargo test --manifest-path exchange/fig-r2024b-v7/Cargo.toml --locked --offline v7_actual -- --ignored
```

The standard test command also checks independently constructed compressed
negatives (not regenerated witnesses). Old separately authenticated v6
witness replay is distinct.
