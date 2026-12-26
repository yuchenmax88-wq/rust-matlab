# Reopening reviewed scientific projects through the native worker

The Rust worker owns validation of both the scientific envelope and its engineering attachment. The WinForms source now asks for a versioned *transport frame*. It no longer scans scientific or engineering file headers in C#. A paired older worker that cannot answer the new request is rejected; it is not retried in a less strict mode.

**What is verified:** Linux ran the actual worker commands shown below. Windows C# compilation and WinForms interaction are pending. For an already runnable alternative, use the [offline receipt page](G3_OFFLINE_REVIEW.md). Its two file selectors allow an independent, separately held receipt comparison. The desktop view requests internal replay **only**. Neither route certifies a reviewer’s identity or the accuracy of a physical model.

## Protocol

Append `--desktop-frame` as the final argument to `workbench science-project-open ABS.rusp` or `workbench science-project-stage ...`. It is opt-in: existing invocations still return `ruat-science-stage 1`, and Save As returns the existing version-specific ACK. No new on-disk format. The old Windows client does not gain v2 support by updating the worker alone.

The ordered LF-delimited ASCII header is shown below. After its blank line the worker sends exactly the original `project` bytes, immediately followed by exactly `preview` bytes of the existing UTF-8 scientific preview. No names or paths appear in frame metadata. The payload itself contains original unredacted inputs and **must not be logged**.

```text
ruat-science-stage 2
project <bytes>
preview <bytes>
version <1|2>
capture-start <offset-in-project>
capture <bytes>
engineering <bytes>
covered <rows>
selected <rows>
external not-supplied
identity not-verified

```

All counts are canonical nonnegative decimal. Interpretation: capture occupies [start,start+capture), engineering occupies [start+capture,project); the lengths must match exactly before allocation in the client. The receiver accepts up to 16 MiB project, 8 MiB preview, 2 MiB + 512 bytes capture. For v1 the two review counts are zero ("no strict replay", not "no selected database rows"); for v2 there must be an attachment and 1 ≤ covered ≤ selected. Unrecognized versions, status strings, malformed numbers, missing/trailing bytes or failed checks are refusals. A v2 transport can carry a v1 *file*. The numbers describe separate version domains.

The ordinary GUI capture path still takes the explicitly selected CSV rows only: it does not attach a model behind the user's back. Opening, replaying a preview, and separately viewing model source are read-only. Saving requires an explicit, new destination. A corpus item stored with noncanonical, legal data text is not normalized when opened or saved. The capture SHA identifies the original scientific selection, not a canonical reformatting or the model. The desktop transport boundary is the known paired companion; the frame is not a signature or a defence against a replaced executable.

## Test scope

Six actual Linux worker pipelines include capture only, ordinary v1 attachment, two distinct 1/2-coverage reviewed engineering projects, 2/2 coverage, and valid noncanonical source bytes/asset lengths. Read/save paths were reopened and compared with prechange frames and independent native receipt checks; otherwise-identical science readings are not evidence for either reviewed circuit. Crossed independently held receipts were refused. A separate reference receiver rejects malformed stage packets; this is not evidence that the C# runtime or Windows UI was exercised.

Run `validation/check_desktop_science_transport.py` with a native executable, the evidence bundle’s `inputs`, and a new output directory. For a Windows machine, `validation/test_desktop_science_transport.ps1 -FixtureDirectory <output-directory>` compiles the real C# receiver together with a small probe and tests all positive/negative frames without displaying a window or retaining raw inputs. A separate proper WinForms open/inspect/save-as test is still required.
