# Explicit hyperedge ordering for sparse physical corrections (private candidate)

Use this only to study how wide rows affect storage:

```sh
cargo run --offline --locked -- physics --backend sparse-hyper-experimental validation/fixtures/g2_hyper_wide/overlap.physics
```

The example exits **3** (computed, unchecked); exit 2 means failure, with no result directory published. The new selector requires `ruat-physics 2`. It changes no default and does not certify a result. It shares the row scaling, singleton pairing, single numerical LU, pivot/range/residual checks and physical equations of `sparse-free-experimental`. It does not change existing sparse or certified modes.

## Which graph is stored?

After pinning singleton pairs, fewer than 64 free unknowns keep the established order. Otherwise a projected free equation row of width d generates a clique. For f free unknowns, choose a packed hyperedge bank only when at least one row satisfies **d(d−1) > f·ceil(f/64)**. A raw row-width upper bound is gathered in an existing row visit. If insufficient, no separate probe runs. Otherwise a temporary array counts the actual projected widths. The alternative below threshold is the original tree representation, not a retry after failure.

No numerical normal equations are formed. Each row's structural set represents one clique. Eliminating a pivot replaces its incident sets by their union minus the pivot. This yields exactly the live neighbors/fill edges of the explicit column-intersection graph, including for nonsymmetric matrices. The next pivot is the least live degree with ascending matched-column ID as the tie break. A set covering every live vertex makes the remaining graph complete, so ascending IDs is the exact tail. Original coordinates are restored before the physical output.

## How to read the receipt

- `max_wide_input_memberships`: original projected row/column incidences for wide corrections, not bytes or expanded pair count. `max_hyperedge_bank_u64_words`: capacity of the packed incidence table only.
- `peak_probe_payload_bytes`: 2f bytes temporarily used by projected-width counters. `peak_hyperedge_payload_bytes`: the owned boxed arrays, **8(f·ceil(f/64)+2·ceil(f/64))+2f** bytes. The pilot is gone before these are constructed. These byte fields exclude stack/handles, allocator overhead, LU, input and shared state; they are not process memory. A failed reservation is not reported as allocated payload.
- The symbolic budget charges one per A4 tree membership or one per eight allocated bytes (rounded up) in the probe/packed phases. The numeric budget counts factor entries. `peak_tree_memberships`, `peak_symbolic_budget_units` and `factor_slots_peak` keep the units distinct. `joint_required_slots` is the largest requirement of the non-overlapping phases, **not** a whole-process byte count. Exact and one-less budget tests cover the transitions.
- `symbolic_work` is a discrete charged visit count (row/column/word scans, initialization, unions and moves). `linear_work` includes it plus the same LU's work. `max_correction_work` is the largest correction, not the total run. None measures wall time. Existing caps stay unchanged: 32 nodes/96 devices/128 unknowns; 2,048 stamp slots; 131,072 factor/symbolic budget units; 8 million units per correction and 100 million per run.

## What the checks establish

Two synthetic ordinary-size circuits, each with 32 nodes, 93 devices and noninteger parameters, have 27 directed transconductances concentrating coefficients in one or two rows. Three of four corrections per circuit actually use the packed representation. Against an independently stamped two-order SciPy solution, each circuit's 500 node/branch rows stay within 4.45e−16 in its tested V, A and W columns. A4's physical CSV is byte-identical. Joint capacity falls from 1,093 to 374 and from 755 to 413; aggregate linear **work increases** from 49,246 to 250,708 and from 39,997 to 264,421. Run `python3 validation/fixtures/g2_hyper_wide/reference.py` for independent voltage checkpoints.

A standalone 130-by-130 full-clique correction goes from A4's 16,900 units / 436,982 work to 429 / 21,184 (numeric peak 388; 3,428 owned symbolic bytes). Natural order still costs less at 388 / 18,972. Conversely, a 400-variable matrix with a partially wide row consumes the entire 8-million work allowance while A4 solves at 41,199 units / 1,645,585 work. **Do not use this as a default or as a speed claim.** Independent enlarged-scope CLI studies with 42 physical meshes and exact 845/965-scale budget edges exercise the original narrow tree path, not a larger production limit or a packed-path win.
