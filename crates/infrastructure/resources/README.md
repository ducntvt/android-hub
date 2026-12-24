# Bundled SDK plan

`sdk-install-plan.json` is the single canonical manifest compiled into the app by `src/sdk/plan.rs`. See [ADR 0040](../../../docs/decisions/0040-scaffold-organization.md) for the original move. This folder contains required resources, not test output.

To review an update, save official Google repository and system-image XML metadata, then generate a new candidate at a new path:

```bash
python3 scripts/prepare-sdk-manifest.py \
  --repository /path/to/repository2-3.xml \
  --image /path/to/sys-img2-3.xml \
  --output /tmp/sdk-install-plan-candidate.json
```

Run from the workspace root. Review package/revision/architecture, checksums, sizes, URLs and license changes before replacing the canonical JSON. The generator refuses to overwrite its output. Keep acceptance false; user consent occurs in the app for the exact license hashes. Run `bash scripts/check.sh` and rebuild after replacing the resource. Do not embed an accepted license state or add a second live manifest under reports.

For a reviewed update, keep the corresponding XML files in
[`docs/reports/sdk/sdk-installer/`](../../../docs/reports/sdk/sdk-installer/).
The manifest test regenerates the plan in memory from those inputs and compares it with the bundled JSON.

## First-run Java

`temurin-21-LICENSE.txt` is the unmodified LICENSE from the macOS aarch64
JRE in [Eclipse Temurin 21.0.13.1+2](https://github.com/adoptium/temurin21-binaries/releases/tag/jdk-21.0.13.1%2B2).
Review the archive URL, root directory, byte count and SHA-256 in
`src/sdk/workflow/environment.rs` together with this file on every update.
Hub ships only the license and obtains the JRE after explicit consent.
