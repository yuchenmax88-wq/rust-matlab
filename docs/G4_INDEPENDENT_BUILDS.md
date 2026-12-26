# Independent Linux build check (private, same host)

## Prior failure with the standalone helper workspace
Two distinct clean source directories, same Rust toolchain and offline locked build, produced byte-identical main release CLI and offline HTML. Both actual single-file offline WASM/Node tests passed.
The optional observation helper did not reproduce bytewise. Its normal release binaries included their respective absolute source paths. Remapping source/Cargo/toolchain prefixes and stripping symbols removed the observed absolute source strings but did not make the binaries equal. In two further cross-directory builds matching the main profile (LTO, one codegen unit, opt-level s), using individual or identical remap flags both produced distinct helper digests; the same per-directory digest was obtained in both LTO trials. We did not hide or discard this difference. The stripped binaries were used to produce two private package archives. Both actually ran the same graph, M2 physical result triple and 201 original observation rows in relocated installation directories with no PATH; missing companion was refused, tamper detected. Package contents were semantically equal under these tests but package hashes differ. A reproducible package cannot yet be claimed. Future work should investigate Cargo package IDs/codegen or require an explicitly fixed build path, then independently retest. No binary released or pushed.

## Fixed-path positive control
A separate test unpacked the exact 494-test source archive into one fresh,
canonical absolute source path and built the helper at one canonical target
path. It moved that whole build aside, unpacked the same archive again into
the same absolute source path (a new source tree and new target), used a new
temporary directory and the same offline toolchain/profile and repeated the
build. Both helpers were byte-identical; observed absolute build-directory
strings were absent after remapping; two full packages combining the separate
main and HTML builds with these two helpers were byte-identical and passed
the same relocation checks. That was a fixed-path positive control for the old recipe, not evidence that different roots reproduced.

## Cross-directory test with the packaging-only workspace

A standalone helper build put some local path dependencies outside its Cargo workspace. In the 528-test snapshot, eight different clean source roots gave five executable digests even with the previous path remaps and release profile. Registry crate IDs stayed the same, but the local crate IDs passed by Cargo to rustc and the codegen-unit names differed. In one pair, differences included .text, .rodata and unwind tables, not just the ELF build ID. Supplying the very same list of remaps to both builds did not fix that pair.

Use the build command in [the Linux pilot guide](G4_LINUX_RELOCATION_PILOT.md). It makes a fresh copy of the four local build inputs in a single packaging workspace, reuses the helper's checked-in lock and vendored dependencies, and remaps that temporary root. It does not change the actual project workspace, source, numerical implementation or runtime checks. The compiler still sets crate identities; no post-link binary normalization is applied.

On the same Linux x86-64 host under the same pinned toolchain, two clean builds used different source, temporary, target and installation paths (including whitespace and non-ASCII). The main CLI, helper, offline HTML, all 41 package files and the compressed archive matched byte-for-byte. A crossover on two roots that previously disagreed also reproduced the helper. The relocated graph, physical outputs and original recording rows matched; missing-companion and changed-recording checks still refused. The package contents and modes were unchanged relative to the prior packaging recipe except for helper bytes and their checksum. These are same-host measurements, not a cross-machine, older-runtime, Windows or signed-release claim. The checksum list needs an independently trusted reference before it conveys authenticity.
