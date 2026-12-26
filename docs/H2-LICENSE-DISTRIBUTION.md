# Research delivery notice profile: RUAT-DISTRIBUTION-LICENSES 1

This profile is for the H2 bounded NPN math research source. It is **not a
release approval, new numerical compatibility promise or change to RUAT's
standard root MIT license**. The mathematical derivative of Rust libm 0.2.15
preserves the original upstream and FreeBSD/Sun copyright/permission notices.
See the exact offline bundle [RUAT-DISTRIBUTION-LICENSES-v1.txt](../licenses/RUAT-DISTRIBUTION-LICENSES-v1.txt).
The root LICENSE, upstream license and derivative notice are fixed reviewed
inputs. Verify externally approved source/build/artifact records; package
SHA-256 is content identity, not a publisher signature.

New Windows paired GUI/CLI packages still have precisely five members. The
same canonical complete license is in the freshly built app directory and
the ZIP's LICENSE.txt. Do not ship individual EXEs by themselves without
the required notice. Under the existing pinned release compiler recipe,
after actual cold builds and full tests, use fresh local paths:

```powershell
./desktop/build.ps1 -OutputDirectory $freshApp -TargetDirectory $freshCargo -ReleaseCompilerPackage $pinnedNugetFile
./desktop/fingerprint-portable-source.ps1 -OutputFile $newSourceManifest
./desktop/package-portable.ps1 -AppDirectory $freshApp -OutputFile $newZip -LicenseProfile 'RUAT-DISTRIBUTION-LICENSES 1'
./desktop/verify-portable.ps1 -PackagePath $newZip -ExtractDirectory $newExtract -LicenseProfile 'RUAT-DISTRIBUTION-LICENSES 1' -ExpectedArchiveSha256 $independentlyRebuiltApprovedZipDigest -RunNativeTests
```

The expected archive digest is from a separately retained approved release
record, not copied from an untrusted incoming package or its own manifest.
The verifier reads the same opened bounded archive and checks the independent
digest, strict existing manifest, expected full notice and profile before
extraction. Prior historical root-MIT-only packages remain inspectable using
their reviewed original source scripts, or explicitly select
`-LicenseProfile legacy-pinned` with their previously approved independent
archive SHA-256. No automatic old/new detection or downgrade. Old archived
packages and original expected hashes must not be modified. The earlier
version-specific build/acceptance documentation describes its original
artifacts and commands, not this new notice profile.

The private Linux relocation pilot keeps the original root LICENSE, adds
the complete notice bundle under licenses/ and retains the existing
optional observation helper vendor licenses. Its full real relocation
tests and manifest remain required. The offline HTML is still one file,
with full static Software licenses / 软件许可 text readable without
JavaScript or network. The standalone WASM blob should not be distributed
bare; accompany it with the complete notice. No change to native CLI
computation, engine identity, budgets, WASM ABI or GUI algorithm is implied.

Additional independent artifact checks, from the exact approved source:
```sh
python3 -B validation/check_distribution_notices.py .
python3 -B validation/check_distribution_notices.py . --html target/RUAT.html --wasm target/ruat-workbench.wasm
python3 -B validation/check_distribution_notices.py . --windows-zip /path/to/new.zip --windows-profile 'RUAT-DISTRIBUTION-LICENSES 1' --windows-sha256 APPROVED_EXTERNAL_SHA256
python3 -B validation/check_distribution_notices.py . --linux-tar /path/to/new.tar.gz --linux-sha256 APPROVED_EXTERNAL_SHA256
```

These checks attest the fixed licence text and actual independent artifact
hashes, not numerical accuracy or launch success. Real offline Node testing,
both-platform CLI, native WinForms/package extraction, previous historical
locks, full quality and resource/performance gates remain independent.
For new actual application startup measurements from an approved ZIP, the
fixed verifier/common pins and explicit license profile are in
`desktop/measure-app-start.ps1` protocol/report 2; historical protocol 1
receipts are not changed or reused as measurements of this release.
