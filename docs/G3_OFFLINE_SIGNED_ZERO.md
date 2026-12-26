# Keep signed zero in numeric downloads

For `Z=[−1−0i,−1+0i]`, angle uses the direction of approach to the negative real axis: the original native workspace yields `[−π,+π]`. The offline page correctly held both signs, but its variable CSV and workspace JSON download used JavaScript's default spelling `0` for both. Feeding the old CSV back to the same native CLI produced `[+π,+π]`. This was a data exchange defect, not a changed solver or a claim that the two zero values differ under ordinary equality.

Finite numeric CSV downloads now emit the sign bit as `-0`; all other numeric spellings, delimiters, names and row-major layout retain the existing format. JSON still has ordinary numeric tokens, never string encodings and never an altered key or caption. Current engines can emit the standard raw JSON number. Older engines use two standard serializations of the same inert data, the second substituting one digit solely for actual negative-zero numbers; only positions at which the serializations differ are emitted as `-0`. With no such values the original JSON text is unchanged. No parser or scientific calculation is added. Native project, workspace snapshot and waveform download bytes are unchanged. Other software may still normalize signed zero: retain the native snapshot for its complete history and types.

Tests drive the generated page, real embedded Rust/WASM and actual Node object URLs/Blob bytes. Only file inputs, table and download anchors are simulated; the harness (not a browser) saves the captured payload on temporary storage for old-CLI reimport. Both real/imaginary parts, both zero signs, decimal/exponent extremes and quoted strings are checked. Default and forced older-engine JSON paths each export a full 100×1000 matrix and preserve 50,000 positive and 50,000 negative zeros. The previous open/cancellation race and read-only review gates stay separate.

```sh
node validation/check_offline_numeric_download.mjs target/RUAT.html /path/to/ruat new
```
