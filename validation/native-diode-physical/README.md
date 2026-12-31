# Independent diode physical acceptance (N2d9 direct-only stage)

Parent 19f0e3593d716990820e85538818e55336cd42f3. Contract SHA256
9fd678c4e50b6af3ffc2d0946f79837b56b335cc344af09e33b614d951f2331a.
Source-free math using Python Decimal at 120 decimal digits, no product
diode exponent or stamp logic imported. Reference values rounded to IEEE
binary64 once only for comparison. Independent monotone bisection of
current-driven RC function, no future state guess.

Files:
* diode_oracle.py: authored analytic Shockley I=Is*(exp(V/nVT)-1);
  R voltage/current, diode absorbed power V*I distinct from R, capacitor
  and inductor derivative laws, BE/BDF2 source work and storage changes/
  defects, fixed BDF2 G-energy identities. Decimal source balance verified
  before reference. 11 reference models, 20 states; fixtures reproduced
  byte-identically before freeze.
* native_diode_physical_public_v.rs: actual public direct evaluator,
  signed physical audit, accepted-state and typed refusal checks. Contains
  the generated bit constants inline, no file lookup or dependency.
  - 6 known Initial direct law isolations: forward, reverse, zero, reversed
    terminals, voltage source absorbing while current source supplies,
    two opposed unequal diodes (real diode count=2 and total dissipation).
    Physical actual current recomputed by native audit; separate diode
    optional receipt count, absorbed W and Initial interval work None.
  - Deliberate wrong physical KCL with actual diode law and correct clamp
    voltage. Evaluator still succeeds, actual physical audit must refuse.
    Separate extreme diode powers: bias q=1 with Is=nVT=V=2^-600 or 2^700,
    actual law/derivative representable; true nonzero V*I underflows or
    overflows respectively, actual diode Device index0 rejects Power.
    Existing scaled-law extreme bias/current/derivative typed refusals
    preserved (not claimed physical tests when evaluator could not bind).
  - Two mixed RLC histories (fixed and variable BDF2, voltage clamp drive)
    and two true nonlinear RC current-driven histories, BE then equal or
    unequal BDF2. Initial guess is authored zero only; actual accepted
    predecessor's immutable values supply subsequent predictor. The
    independent references include signed terminal/branch values, separate
    diode W/J, literal resistor W/J, actual storage changes/defects and
    G energies, unchanged strict physical 64 EPS bounds. Any real typed
    solver refusal is an explicit failed test with authentic accepted
    prefix in panic log, not a fabricated success or fallback. Root may
    separately report a bounded direct-law gate without claiming trajectory
    completion if needed; no numerical tolerance change.
  - Explicit ignored large test: real connected 100,000 nodes, 200,000
    unknowns, 399,999 records (100k voltage clamps, resistors, diodes and
    adjacent 99,999 resistor chain). V=1/4, each diode Is=1/16 and nVT=1,
    independent actual initial source current = -(V+Is*expm1(V)).
    Actual full accepted equilibrium, all 200k coordinate values scored;
    diode count 100,000, true separate and aggregate power. This is a
    known equilibrium admission/physical verification, not a large
    nonlinear iterative solve or throughput claim.
* verify_wire_boundary.py: deliberately valid diode-bearing text/binary
  carriers must remain unsupported in direct-only stage for raw V1/V2/V3.
  Actual CLI must return typed Source/WireUnsupportedKind with zero prefix
  and zero raw output; no silently truncated energy receipt and no
  fabricated transport support. No diode transport or viewer claim.

Run actual independent direct tests after root copies staged Rust source into
tests/native_diode_physical_public_v.rs and compiles. Explicit optimized scale:
    cargo test --release --locked --offline --test native_diode_physical_public_v -- --ignored --nocapture --test-threads=1
Then direct-only transport refusal:
    python -B verify_wire_boundary.py /actual/ruat --logs /fresh/log/path

The existing 256 EPS numerical reference comparison is used against exact
independent ideal values; zero must be zero. Actual strict original physics
64 EPS and energy allowance are separate required gates (not replaced by
the numerical comparison). For extreme-scale cases only specified typed
refusal is valid. No candidate source was read, compiled or executed before
freezing. No claim of new raw schema support, adaptive time stepping or
Matlab equivalence.

R2: the original frozen 100k fixture exposed a genuine conservative cumulative power-balance bound refusal. The independent aggregate Fraction oracle and separate actual 4096-node regression now also cover two-level compensated category totals; no numerical threshold or original fixture changes. The old no-diode raw comparison data are 30 actual parent synthetic streams, with original work/peak/bytes; run verify_diode_direct_wire_boundary.py with candidate CLI, --source repository root and --logs fresh directory. Direct-only stage intentionally blocks diode at wire SourceBind for all hosts.

N2d10: diode-aware truthful raw/selected output is now explicitly admitted. Historical direct-only wire refusal is no longer a current requirement; original no-diode exact checks remain, and the actual diode count/physical fields and acceptance now have their own independent checks.
