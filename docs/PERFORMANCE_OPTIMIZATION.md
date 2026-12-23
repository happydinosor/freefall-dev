# Phase 10 engineering review

Baseline is 46d176b (0.6.2). See [results](BENCHMARK_RESULTS.md), [profiles](PERFORMANCE_PROFILES.md) and [routing](MODEL_ROUTING.md). All measurements are synthetic. No native drive, paid API or hardware inference was used.

## Screen path

A capture worker has immutable source and mask options, a single outstanding request and one result slot. Source restrictions and consent checks precede processing. Mask rows are zeroed in contiguous slices before any cache comparison. For inputs needing resize, retain one already-masked source up to 6 MiB. An exact match skips resampling. Larger sources always use the scaled comparison. A separate last scaled image avoids JPEG encoding on equal output. This trades bounded memory for avoiding duplicate work. New or changed pixels still take the full resampling path. No lossy similarity threshold or unmasked region shortcut is used.

The selected window is the spatial region of interest. There is no incremental dirty-rectangle codec. Duplicate samples back off by 1.5× to a two-second ceiling. Changes restore the selected FPS ceiling. The four-second stale-result check and frozen-frame age limit remain. A sent frame ID is no longer eligible after the transmission interval elapses. A new reviewed sample and explicit user action are required. Recapture can create a new ID for identical pixels. There is no cross-session content archive. Worker shutdown is cooperative.

## Voice, routing and lifecycle

The PortAudio callback is the only producer of a per-stream CPython SimpleQueue. It checks the configured admission ceiling before copying a block. The consumer can only reduce depth. This relies on one serialized callback per stream. The underlying queue itself does not impose a capacity. Replace the admission mechanism before supporting multiple producers. Callback status, overflow and old samples fail closed. PCM is still copied because callback buffers can be reused by the driver. The 40 ms block duration, energy VAD, 15-second utterance cap, microphone visibility checks and cancellation of obsolete decoding jobs remain. Identical partial strings are suppressed within one segment. Final transcripts always follow normal review. TTS remains mutually exclusive with listening. No recognition accuracy claim.

The frame and transcript paths still have separate task and voice generations. A single task can use one model role at a time. Presets can prevent overlap with the voice workflow. A new listening request takes interruption priority over a pending model task. Queue sizes for control traffic and priority ordering did not change. No new background threads, retries or persistent context were introduced.

Theme style updates run on theme changes. Idle repaint requests are less frequent than active requests. The local child still starts automatically for a visible readiness check. Optional remote provider adapters import on first nonfixture use. Token, discovery and heartbeat deadlines were retained. Aggregate SQLite reads no longer run for every streamed delta. Totals refresh at metrics and terminal events. No improvement in end-to-end launch time is assumed.

## Operational limits

Fresh observation identity, policy scope and each confirmation are preserved. A short context budget can reject a request after a separately authorized vision call already incurred cost. A stop cannot recall bytes already delivered. Verify the real microphone, global hotkey, display path and working set under H20 before changing safety policy.
