# Known issues and validation risks

Open at 0.3.0. Risks are unverified unless explicitly identified as implementation limits.

| ID | Cases | Limit or risk | Mitigation and closure |
|---|---|---|---|
| K1 | H1, H2 | Unsigned build needs Python 3.12 x64. Hardware rendering and native vault operations pending. | Test setup and deletion on Windows. Never elevate or weaken protections. |
| K2 | H3–H5 | WGC uses a conservative single-window guard. Process exclusions cannot identify every sensitive surface. The candidate uses explicit consent and source selection but lacks a separate native capture feature flag. | Stay synthetic during cloud work. Add the dedicated default-off flag before further hardware rollout. Validate scope and restricted desktop transitions. |
| K3 | H6, H7 | Integrated graphics load and local model support unknown. Frozen observations expire after 60 seconds. | Measure on device, keep Fixture available and reject stale results. |
| K4 | H8, H9 | Escape is window-local. No global stop, physical input or real microphone support. | Keep live automation disabled. Test negative controls only. |
| K5 | H1 | Downgrade and schema recovery are documented but untested on the laptop. | Keep a verified prior ZIP and isolated settings backup. Rehearse R3. |

Append new findings with affected commit, case, severity, reproduction, mitigation and retest evidence. Keep resolved entries with the fixing revision.
