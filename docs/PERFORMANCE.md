# Capture performance

Start with 2 samples per second, 960 pixels on the long edge and JPEG quality 75. Reduce to 1 FPS and 640 pixels on constrained laptops. Readability may decline. Windows requires WGC support, Direct3D 11 and a graphics driver that also supports the UI renderer. No minimum RAM or battery-life figure has been measured.

The UI requests samples from a worker through a one-slot channel. One outstanding request and one result slot bound work. Busy ticks are skipped. Samples older than four seconds on arrival are rejected. Unchanged masked RGB frames skip final JPEG encoding and texture upload. Consecutive duplicates increase the polling interval up to two seconds. A change restores the requested rate. The native backend may still process capture events and encode its initial JPEG.

The Screen counters show unique frames, duplicates, busy ticks, last worker duration, JPEG bytes, preview RGBA storage and scheduling target. Preview storage is calculated as width × height × 4 and excludes native and GPU buffers. Target FPS is not measured throughput. CPU, total RAM, GPU power and thermal load require external measurement.

Capture is independent of inference. Transmission requires a reviewed frame under 1,200,001 bytes and a separate click. The configurable minimum interval is 5–600 seconds, initially 15. It applies across sources for the app process. Vision is a separate budgeted call. The preflight pricing estimate uses an allowance for the image, not provider-specific image token accounting.

## Voice · 0.4.0

The callback queues 25 mono PCM16 blocks of 40 ms each, at most 96 KB of queued samples at 48 kHz. Overflow fails closed. A 15-second segment uses about 1.44 MB at that rate before copies and model memory. The meter reports dBFS, backlog and decode milliseconds. Use Debug for sampled resources. Start with a small CPU model on Ryzen AI 7 350. Radeon 860M and NPU acceleration are unverified.

## Desktop · 0.5.0

A single outstanding proposal bounds work. Eight simulated steps per session are permitted by default. UIA uses a separate worker, at most 96 nodes and a 15-second display deadline. Hardware latency is unknown.

## Real-time agent · 0.6.0

See [synthetic timings](END_TO_END_TESTING.md). The UI advances at most one queued transition per update. Deliberate presentation delays and transport waits are outside the microbenchmark. No hardware performance guarantee.

See [0.6.3 implementation](PERFORMANCE_OPTIMIZATION.md), [profiles](PERFORMANCE_PROFILES.md) and [benchmark results](BENCHMARK_RESULTS.md). Duplicate ID suppression requires a fresh changed frame before another send within the capture session.
