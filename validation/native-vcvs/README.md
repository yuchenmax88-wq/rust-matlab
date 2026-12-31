# Independent native VCVS verification (N2d7)

Frozen contract SHA256 c8381af654f743c0c1b7ec1e2c251fa472aa9f593796413388d1d6495ff6b27f.
Parent 89de570ae13f3da517eea1b97a403f4f2db6c5c7.
Fixtures and math authored without reading candidate implementation.
No candidate compile or execution performed before freeze.

Public Rust direct evaluation tests:
- overlapping output/sense ports, exact additive CSC union, real F/Fsum/J and
  Volt/Ampere row units in public Static/Initial/BE/BDF2 modes.
- deliberately wrong VCVS voltage while actual KCL is exact and independent
  rail voltage satisfies its law: actual Initial physical audit must reject
  record 1 with typed VoltageSourceLaw. The exact known solution passes
  physical source power. Static physical audit is not claimed; no Event API.
- independent perturbed mixed R/C/L rows, authentic supplied direct history
  values and exact dyadic F/Fsum/J in Initial, BE, equal-step BDF2. Histories
  here are deliberately explicit evaluation inputs, not accepted simulation
  steps; end-to-end CLI tests exercise actual accepted-state history.

Actual native CLI oracle:
- 6 exact initial isolation models, each genuine binary + text carrier:
  positive/negative gain, signed zero, floating differential sense AND output
  with symmetric grounding resistors, overlapping output and sense, absorbing
  controlled voltage source (V=2, I=+1, absorbs 2 W while independent current
  source delivers 6 W and net source delivered is 4 W). Sense current draws
  nothing; real branch current polarity and signed source power independently
  computed. Initial guesses are explicit exact reference, not predictions.
- two mixed R/C/L changing-rail decks with exact initial only; true current
  predictor BE and equal/unequal BDF2 solve. The independent Fraction oracle
  derives capacitor current and inductor state from their respective
  derivatives and checks source/load/storage energy and fixed-BDF2 G identity.
  Values use existing relative 256 EPS against independent dyadics, zero
  reference must be zero. Actual represented VCVS/source equations and KCL
  independently checked against unchanged 64 EPS; actual physical receipts
  and energy audits must also pass.
- malformed output/sense terminals, gain drive blocked both carriers, gain
  unit V must be rejected rather than interpreted as dimensionless. Text table
  uses existing typed TextCount; raw driver uses UnsupportedDevice.
- real 100,000 output VCVS branches on one driven rail with grounding loads
  and a connected adjacent resistor chain (100001 electric nodes,
  200002 total unknowns, 300000 records). Fully independent equilibrium:
  each V=1, rail branch I=0, every VCVS I=-1, aggregate power 100000W.
  Three actual Initial/BE/BDF2 accepted states. Selected crossing voltage/
  current boundary and last branch index; optional all-output scale.
- actual refusal from changing-rail current predictor may be honestly
  recorded only after a scored complete prior prefix and specific typed
  numerical/physical error. Default program exits nonzero if any dynamic
  refusal, without claiming completion; --bounded-review allows review of
  separately proven direct law but writes full_pass=false. Initial isolation
  and scale cases must succeed. No hidden future guess or tolerance change.

Actual command, after root integrates staged test and builds:
    python -B verify_vcvs.py /path/to/actual/ruat --logs /new/log/path --scale range

Run independent direct Rust tests from the integrated public test file; do not
re-freeze fixture references or edit their values based on actual candidate.
Only the new stage may add tag7; the prior carriers and tests are unchanged.
