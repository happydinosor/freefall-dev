# Running the isolated workload · 0.6.4

Use a disposable checkout and synthetic test account. Follow [test setup](TESTING.md) first, including the pinned submodule and an offline Cargo fetch. From the repository root run

```sh
python stress.py --seed 173 --hz 25 --delay-ms 5 --seconds 60
python -m unittest -v test_stress
```

No application login or device consent is needed. Use Python 3.12 with assertions enabled. The runner only invokes the locked Rust stress test offline. It reads a pinned project JPEG, uses generated silent blocks, a memory ledger and a fixture-only adapter. It has no action translation to native input, external account, microphone, screen service or live provider. Keep the separate bridge regression suite on isolated loopback. Do not substitute customer media.

* Seed 1 through 4294967295 sets the wrapping 64-bit scenario generator. Rate 1–100 controls virtual ticks per second and target producer Hz. Low rates undersample higher frequencies. Delay 0–100 ms applies per 16-character fixture chunk. Seconds 4–600 divides wall time across four profiles. Each segment completes at least one cancellation and one normal request, with ten seconds of cleanup allowance.
* Rust first advances virtual ticks, then runs one Session scenario per 20-second window. The independent bus injects paired screen changes, partials, audio, speech, vision, decisions and proposals. A full request queue must yield immediately to emergency stop. A second sweep times active stops. Scenario selection repeats with identical seed across profiles. The event and reducer loads share a schedule, without a live audio-to-executor connection.
* Python interleaves a producer, one latest-frame slot and one three-stage request at a time. The consumer deliberately reuses the latest synthetic image for distinct fixture requests. It mutes input for simulated speech, cancels every third planner at entry and checks frame association. Each segment closes its ledger and task group. Profiles exercise cadence and buffer/context sizes, without changing application settings.
* Console progress reports profile and elapsed seconds. Open stress-results/stress.html locally for the bilingual light/dark dashboard or process stress.json. Reports contain fixed labels, parameters and aggregates only. Counts cover instrumented loop checks. Other assertions are gates. Failure aborts with nonzero exit before publication. Discard previous output on error. CI publishes only a successful run beside the packages. No benchmark launches inside Freefall.

See [results](STRESS_TEST_RESULTS.md), [faults](FAULT_INJECTION.md), [endurance](ENDURANCE_TESTING.md) and [tasks](TASK_BENCHMARKS.md).
