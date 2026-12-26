# Linux x86-64 private relocation pilot

This is a **same-host Linux developer check**, not a released or signed installer,
not a Windows package, and not a native Linux GUI. It does not authorize
publishing a candidate. The ordinary CLI is still independent of the optional
read-only observation companion.

From one clean source tree and the same toolchain, with dependencies already
available for the vendored helper, build without network:

```sh
cargo run --locked --offline --example quality -- --full --no-bench
# Pick a new absolute helper target (its parent must already exist).
helper_target="$(pwd -P)/target/linux-observation-pilot"
bash validation/build_linux_observation_pilot.sh "$(pwd -P)" "$helper_target"
python3 -B validation/check_linux_portable_pilot.py . target/release/ruat \
  "$helper_target/release/ruat-workbench-observation" \
  target/RUAT.html /absolute/new/private-package.tar.gz
bash validation/check_linux_portable_abi.sh target/release/ruat \
  "$helper_target/release/ruat-workbench-observation"
```

The staging script requires binaries and HTML already built from the same
source/tree; it does not independently attest their origin. It creates a fresh
archive with an exact path/digest manifest, dependency-license copies and only
synthetic observations/models. It then extracts into a new path containing
spaces and Chinese characters and invokes the actual CLI with an unrelated
working directory and no executable search path. It compares graph and physical
results with the direct CLI, refuses a missing same-directory companion, and
checks the original 201 observation rows. It verifies the archive inventory,
and verifies that a changed synthetic input no longer matches the digest list.
The digest list is not a signature.

See [the independent builds](G4_INDEPENDENT_BUILDS.md) for the two complete same-host clean builds from different directories. For this x86-64 GNU/Linux payload, readelf shows interpreter /lib64/ld-linux-x86-64.so.2. The main CLI needs libgcc_s.so.1, libm.so.6 and libc.so.6 and references glibc symbols through GLIBC_2.39. The companion needs libgcc_s.so.1 and libc.so.6 and references symbols through GLIBC_2.34. Thus glibc 2.39 is a **necessary symbol-version floor for the pair**, not a tested minimum operating system. Execution here was on glibc 2.41; a clean 2.39 installation, other hosts and Windows were not tested. An ABI readout for the actual binaries takes priority over numbers from this pilot.
