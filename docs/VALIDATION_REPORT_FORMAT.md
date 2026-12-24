# Redacted validation report · schema 1

Preview creates a frozen pair of documents. Select Markdown or JSON to see the exact text, scroll through it and save only after review. Save each format separately. Refresh preview after changing settings. Files replace validation.md or validation.json atomically in the [data directory](PORTABLE_MODE.md). No automatic upload, restoration or background test.

The header records version, CI commit or dev, current performance profile, connection state and measured startup ms if available. Each row includes a fixed task, reproduction step, expected result, manual or probe method, outcome, fixed error category and optional numeric evidence. The remaining list includes skipped and unavailable checks. Native input, hardware acceleration and global stop cannot be certified by this report.

Windows version comes from the kernel version during explicit probes. The hardware row reports logical cores, total and available GiB, sampled system CPU percent, brain RSS MiB and target model matches or other. This is a point sample. Disk GiB applies to the interpreter drive. Probe ms measures Rust dispatch to UI receipt including scheduling and polling. Manual duration and network inference latency are unavailable here. Missing fields and null values mean unknown. Use a separate report for each package and session.

Reports are reconstructed from fixed instructions and constrained fields. They exclude free-form error messages, model responses, endpoints, audio, transcripts, frames, device names, window titles, paths, usernames and credentials. Hardware combinations may still identify a computer. Keep reports private and delete after review. Do not send settings, usage databases or screenshots as substitutes.
