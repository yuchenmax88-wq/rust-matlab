# Bounded R2024b SLX exchange

This standalone opt-in adapter accepts a fixed-step scalar Constant–Gain–Out1 chain within the verified R2024b profile. It does not execute MATLAB, resolve linked content, import arbitrary Simulink projects, or treat unknown blocks as runnable. The expected ConfigSet is identified by an SHA-256 fingerprint over its validated canonical event stream. The original configuration document and sample archive are not included. Code-bearing configuration fields and effective time/solver/I/O options are checked before the fingerprint comparison.

Run default source-only tests with `cargo test --locked --offline`. The authentic synthetic transport tests require a separately verified witness path in `RUAT_TRANSPORT_WITNESS` and the explicit `-- --ignored` test selection.

## Explicit Windows R2024b 20-role passive witness profile

The original 18-role profile remains the default. The additional profile is a separate
opt-in and does not auto-detect, strip, repair, or repackage an SLX:

```
ruat-slx-r2024b inspect --profile r2024b-windows20-passive-v1 INPUT.slx
ruat-slx-r2024b import --profile r2024b-windows20-passive-v1 INPUT.slx NEW.ruaw
ruat workbench run NEW.ruaw NEW_OUTPUT_DIR
```

This deliberately bounded first Windows profile only maps the audited stateless built-in
Constant (literal 2, period 1) → Gain (literal −3) → Out1 (port 1) chain, fixed-step
discrete t=0..3. The exact release, original typed connection structure, empty
default-bearing/dictionary/schedule profile, effective solver/observation settings
and separate full canonical ConfigSet fingerprint are required. The omitted default
port properties are not asserted to be explicitly present in the source; the
independent R2024b synthetic witness had real, scalar, double, fixed-width ports
at period/offset [1,0] throughout. Other literal values, blocks, inherited rates or
configuration cannot be inferred from this first witness. The source's signal/DSM
logging settings remain on only within the closed three-block model with no marked
signals or data stores. No MATLAB object, code-generation setting or code is run or
restored.

The two additional exact package roles are a passive thumbnail and a single benign
HDL subsystem declaration. They are validated, not generically ignored: closed OPC
content and link tables, fixed HDL XML, and a 500×500 RGBA8 thumbnail with permitted
chunk order, CRC-32, bounded exact zlib/Adler-32, and legal row filters. No pixels are
rendered or returned, and no HDL behavior is implemented. Existing 65,536-byte semantic
selected cap is unchanged; the extra stored-body stage has its own 16,896-byte cap,
and thumbnail expansion is fixed at 1,000,500 bytes (not a general ZIP allowance or a
process RSS guarantee). The same five legacy auxiliary payloads remain deliberately
unread; no hidden pointers in them are resolved.

The returned native project stores the source names, exact wiring, bounded positions
and a provenance comment containing the explicit profile and SHA-256 of the complete
unchanged input bytes. This identifies the source at import time; it is not an
authentication signature or a claim that an edited native project is still an exact
projection. The new original source archive and private supporting metadata are not
included in this repository. To run the new independently authenticated original
transport tests, verify the carrier separately, set `RUAT_WINDOWS20_WITNESS` and the independently pinned `RUAT_WINDOWS20_WITNESS_SHA256`, and run
`cargo test --locked --offline windows20 -- --ignored`. The native solver's status
without an embedded independent reference remains unchecked even after an external
numerical comparison; no automatic upgrade to verified.

## Explicit v2 typed scalar graph projection

The separately selected `r2024b-windows20-scalar-graph-v2` profile uses the
same checked A46 Windows R2024b 20-role transport and passive payload bounds,
configuration fingerprint, dictionary/schedule/default/diagram/interface and
release checks. It does **not** widen the default legacy 18-role profile or
the fixed v1 chain.

```
ruat-slx-r2024b inspect --profile r2024b-windows20-scalar-graph-v2 INPUT.slx
ruat-slx-r2024b import --profile r2024b-windows20-scalar-graph-v2 INPUT.slx NEW.ruaw
ruat workbench run NEW.ruaw NEW_OUTPUT_DIR
```

This first compositional profile accepts a closed stateless dimensionless
tree with 2–5 scalar built-in blocks and at most four direct lines: Constant
(period 1), Gain, two-input positive Sum and a single terminal Outport named
Out1. Each ordinary input is assigned exactly once, each nonterminal output
has precisely one direct consumer, all nodes feed the terminal, and cycles,
branch elements/fanout, unused nodes, unknown fields, callbacks, explicit
unproven type/rate/shape/default overrides and unsupported blocks refuse.
The exact saved Sum PortCounts in=2 out=1 template uses its omitted positive
input signs: the genuine source producer set Inputs=++ and the actual
scalar compiled ports and independent samples support that witnessed
default; arbitrary alternate signs or additional properties are not
inferred. The source compiler observations of inherited values apply to
these specific built-in stateless contracts, not all Simulink objects.

The initial numeric proof accepts canonical signed integer/decimal literals
with magnitude at most 1,000,000 and up to six decimal places whose exact
rational value is binary64 representable; no expressions, exponent notation,
non-dyadic decimal values, NaN/Inf or negative-zero literals. Every static
multiplication/addition is independently represented as bounded signed
integer over a power-of-two denominator. The result must be exactly
representable in binary64 (at most 53 significant bits after removing
trailing powers of two), not merely finite after rounding. Positive zero
and exact cancellation are representable; a mathematical zero multiplication
that would produce negative zero is refused explicitly until the complete
native signed-zero contract is proved. This avoids silently mapping a true
MATLAB -0 to +0. Real negative-zero diagnostic is not a positive fixture.
These are deliberate conservative first-profile boundaries, not limits of
Simulink itself.

The native project uses the ordinary graph compiler and executor, genuine
component definitions and direct port mapping, not a precomputed constant
output. It retains original block names, mapped source SIDs and port indices,
positions and full acquired input SHA-256 in source provenance comments.
The dynamic inspect/import schema v2 includes a mathematically proved
out1_binary64 static value, explicitly not a simulation result or independent
reference; the native engine remains unchecked without an embedded reference.
The source identity and source-time proof refer to the import, not later
edited native projects or signer authenticity.

The three genuine synthetic MATLAB sources and the separate signed-zero
diagnostic are not distributed with the code. To reproduce the original
specialty tests, externally authenticate and set RUAT_SLX_GRAPHV2_INT,
RUAT_SLX_GRAPHV2_DYADIC, RUAT_SLX_GRAPHV2_SUM and RUAT_SLX_GRAPHV2_NEGZERO with
their respective _SHA256 variables, then run:

```
cargo test --locked --offline graph_v2_actual -- --ignored
```

The default suite also runs independent exact-rational boundary fixtures and
source-only composed graphs via the actual native engine. These synthetic
semantic fixtures are not purported genuine MATLAB containers.
