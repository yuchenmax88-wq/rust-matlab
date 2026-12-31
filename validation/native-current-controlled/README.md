# Independent current-controlled native source validation (N2d8)

Parent c2c6602959b874d49feeda3efcfda47debb3a4cf; contract SHA256
81510c7234f4f1cf8c9943b43fcd3190e7e0313be3f61264306d826203a31aea.
Source-free fixtures and exact Fraction reference derived before candidate.
No candidate source inspection, compile or execution before freeze.

Canonical tag8 CCCS / tag9 CCVS. Sense is authenticated authored branch
ordinal, current orientation positive-output terminal to negative-output
terminal. CCCS is dimensionless, CCVS ohms. Neither draws extra sense current.
Records use final unused sentinel u64::MAX; text b<ordinal> canonical.
Reference source law and actual KCL are evaluated independently.

Public Rust direct test (native_current_control_views_public.rs):
* Well-conditioned self CCVS b0 and CCCS coupled to its own actual branch:
  v=2i, KCL v+i/2=5. Exact perturbed F/Fsum/J and A/V row units through
  Static/Initial/BE/BDF2. Physical Static remains typed unsupported, not a
  new interface. Deliberately KCL-balanced wrong voltage law must still
  reject actual Initial physical audit at CCVS record 0. Exact physical
  solution v=4, i=2: CCVS absorbs 8 W, CCCS delivers 4 W, independent source
  delivers 20 W, net delivered=16 W and R loss=16 W.
* Actual capacitor and inductor current references b0 and b1 (not devices
  or nodes): CCCS injects 2*i_C; CCVS constrains v=3*i_L.
  Perturbed exact dyadic F/Fsum/J, Port signs, row units, deduplicated CSC
  in Initial/BE/equal BDF2 with explicit direct history operands.
  These direct history inputs are mathematical view isolation, not claims
  of accepted trajectory. CLI current predictor tests exercise true history.

Actual native CLI:
* 11 initial isolation models on binary and text carriers. Positive,
  negative, signed-zero and reverse meter polarity each for CCCS/CCVS.
  All control sources precede actual zero V current measuring branch,
  so forward references test whole authored catalog; gain and branch
  polarity independently scored. CCVS self; coupled CCCS/CCVS (CCCS
  absorbs 4 W while CCVS delivers 8 W); mutual CCVS forward and reverse
  references with independent current injections. Exact known initial
  guesses explicitly isolate source law, no hidden future guesses.
* Four real current-predictor mixed RC and RCL trajectories: equal and
  unequal BDF2, current measured by series zero-V branch; all dyadic
  values independently derived with Fraction. Physical source/storage/
  KCL/energy, actual represented source equation and strict unchanged
  64 EPS receipt bound; existing numerical comparison 256 EPS and exact
  zero reference. Actual typed genuine refusal from a dynamic solve is
  recorded only after a scored complete accepted prefix, with matching
  ordinal/time; default script fails incomplete gate (exit 3). The explicit
  --bounded-review option writes full_pass=false for separate root review,
  never labels a refusal success.
* 13 malformed binary/text comparators: out-of-bound CCCS/CCVS branch
  ref, maximal u64 ref, raw sentinel, identical output terminals,
  CCCS/CCVS gain drive. Additional 2 unit and 4 canonical-token errors.
  Bad sentinel only expressible in binary. Typed stage/code, zero
  fabricated accepted/output prefix. No automatic old record/node alias.
* Genuine 100,000 CCVS output branches, 100,000 CCCS controls, 100,002
  electrical nodes, 200,004 total unknowns, 400,002 records. All 200k
  control references point forward to last ordinal 100001, actual meter
  on a source/resistor loop. All outputs have R=1 and adjacent neighbor
  R=1, common rail 1 V, meter potential 0 V. Independent exact equilibrium:
  all output V=1, each CCVS I=-1/2 A, CCCS injects +1/2 A, rail
  branch -1 A, meter branch +1 A. Net source and R loss 100001 W.
  Three authentic Initial/BE/BDF2 accepted states; selected range
  99999:5 crosses output/rail/meter/first CCVS currents, 200002:2
  reaches last voltage-source and measured current. Optional whole
  output (--scale all). No time/throughput claim.

All 22 model binary extents, 21 corresponding text records (no raw sentinel
in text), 15 independent ideal model trajectories and represented ideal
current/voltage/KCL equation checks passed before freeze. Additional unit
and token fixtures verified different from canonical input. A small 10-node
scale model was independently checked; actual 100k scale not run before
candidate. Root integrates the public Rust test and builds, then executes:

    python -B verify_current_control.py /actual/ruat --logs /fresh/output --scale range

Keep frozen fixtures and references unchanged based on candidate output.

N2d9 portability audit: the N2d8 Ubuntu remote scorer reported an ideal-zero energy component as 2^-106, but the historical runner had not retained the raw state. The frozen models/reference and original raw coordinate checks remain unchanged. When an ideal-zero fixed-G dissipation belongs to a genuinely present single storage device, the scorer now checks the exact independently reconstructed binary64 result from the three actual accepted raw states at state_end (otherwise the original comparisons hold). This admits only a proved measured-history value, not an arbitrary tolerance; synthetic nextafter checks reject incorrect zero/nonzero outputs. Linux CI retains actual raw/status/error files even on failure. No declaration of remote cause beyond the actual failure evidence.
