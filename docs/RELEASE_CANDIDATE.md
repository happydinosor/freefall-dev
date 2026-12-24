# Freefall 0.6.5 · first hardware-validation candidate

For a supervised Windows 11 x64 trial on December 28, 2026. Unsigned, simulation only. Real input is locked. No hardware qualification or production approval.

[Thai quick start](QUICK_START_TH.md) · [Install](INSTALLATION.md) · [Stages A–J](PHYSICAL_TEST_GUIDE.md) · [Known issues](KNOWN_ISSUES.md) · [Rollback](UPDATE_AND_ROLLBACK.md)

The [new center](HARDWARE_VALIDATION_CENTER.md) guides 24 checks, with individual local probes and manual evidence. It starts no device or inference automatically. Preview aggregate results in Markdown or JSON before saving. Use the included synthetic files in docs/samples. The portable ZIP and per-user installer include the runtime and guides. The outer artifact adds hashes, manifest, inventory and stress results. Use the docs inside the extracted bundle for relative links.

[English dark UI](images/validation-en.png) · [Thai light UI](images/validation-th.png). These development screenshots came from an isolated Linux Xvfb display. The successful check in Thai was an authenticated local Brain reply. No physical devices were tested.

## Cloud measurements

Base 5a934eb versus candidate working tree. Same Linux x64 debug build flags, Python 3.12, Rust 1.100, methodology from [regression investigation](PERFORMANCE_REGRESSIONS.md). One batch per revision. UI progress label adjustment followed timing. No changes to the frame algorithm, safety processing or renderer settings.

| Metric | 0.6.4 | 0.6.5 |
|---|---:|---:|
| Idle UI + child CPU, one core equivalent, 15 seconds after 5 s warmup |37.67%|34.07%|
| Changed masked frame median / P95 / P99 ms, 100 samples |93 / 175 / 350|98 / 225 / 403|
| App self-test median / maximum ms, ten launches |524 / 870|520 / 704|
| Child first token line median / maximum ms, ten launches |356 / 538|299 / 472|

Xvfb software UI accounted for almost all idle CPU, still above 3%. P99 selects the maximum here and rose about 15%. Unchanged capture code and prior batch variability limit attribution. Startup includes teardown in the application sample. No reproducible candidate-specific cause established. Recheck first paint, idle power, DPI and frame tails on the laptop before changing rendering policy.

The [150.245 s soak](validation-soak.json) used seed 173, 25 Hz and 5 ms mock chunk delay. Four sequential Python segments completed 782 previews, cancelled 394 planners and started 3,528 fixture stages. RSS end minus start per segment in bytes was +110592, 0, 0, +4096. Worst per-segment cancellation P95 was 1.56 ms. Same shared cloud machine with overlapping builds, virtual UI and test workloads. No leak conclusion. Separately, 12 virtual scenarios across profiles and durations processed 4.68 million ticks with maximum queue 32, 612 bounded recoveries and 100 active stops (P95 881 ns at reducer return). No physical or external stop timing. Windows CI targets 90 seconds with separate artifact measurements.

See [release gate](RELEASE_READINESS.md) for remaining conditions. Neither candidate status nor test results change the native lock.
