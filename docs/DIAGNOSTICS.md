# Local diagnostics · 0.6.2

Choose Detect local capabilities on the final setup step or Debug console. Start with the brain online. This is an explicit probe. No screen frame, microphone stream, key read, model inference or emergency hook is needed.

| Report | Meaning |
|---|---|
| OS, version, architecture, CPU name, cores and load, available and total RAM, free app-volume space | Detected host information. Free disk can differ on the data volume. |
| GPU names and count, display rectangles | Best-effort Windows WMI and monitor enumeration. No GPU or NPU acceleration test. |
| Python version, brain status and memory | A report demonstrates an authenticated round trip at that moment. |
| mic_count and credential_module | WASAPI enumeration and module availability. Permission and vault operations remain untested. |
| ollama and lm_studio | TCP listener on loopback 11434 or 1234. Service identity and model readiness remain unknown. |
| Emergency and screen | UI control and build presence only. Physical hotkeys and capture remain unverified. |

Missing or null values mean unavailable or unverified. Export writes diagnostics.json to the [active data directory](PORTABLE_MODE.md). Although raw prompts, account names, keys, paths and device IDs are excluded, hardware details may identify a system. Review before sharing. The Ryzen AI 7 350 and Radeon 860M laptop remains a physical test target.

For a missing brain verify the full extraction and port 18765. Restore a verified bundle if runtime files are missing. Reopen AI profiles and select Retry connection. No paid test is needed.

## 0.6.5

Use [individual probes](HARDWARE_VALIDATION_CENTER.md) instead of the full debug survey when testing a single capability. See [report fields](VALIDATION_REPORT_FORMAT.md).
