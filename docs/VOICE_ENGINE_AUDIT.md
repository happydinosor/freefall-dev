# Voice path and persistent worker proposal

## Observed

voice.py:198–235 FasterWhisper.decode checks local weights, creates an isolated Python subprocess, constructs WhisperModel with CPU int8, four threads and local_files_only, passes WAV through stdin and kills unfinished work on cleanup. listen:237–368 selects an engine per session. Only fixture and local HTTP get incremental chunk decodes. Faster uses one new child per **final decode**, not per microphone block. Five calls on one Python object requested five model-constructing children in [the mocked spawn trace](../audit/evidence/spawn.json). No model was loaded. Unknown cold start, throughput and Thai accuracy.

The default Windows lock does not contain faster-whisper, CTranslate2 or its decoder dependency set. An external Python installation cannot by itself make imports work in the isolated bundled interpreter. Selecting the engine is not proof of deployability. The local HTTP alternative requires a separately configured service. No native streaming STT or guaranteed speech accuracy. Fixture.decode returns a language sample regardless of audio meaning.

In Rust, suggestion and complete (src/voice.rs:49–85) use substrings, a wake prefix and sentence-tail rules. Final input stays available for review, leaving Understanding visible (has_input lines 90–92, main.rs:208, realtime.rs:542–551). Review copies text. It changes neither consent nor authorization. TTS is user initiated. Feedback protection does not prove echo rejection on speakers.

## Proposed design only

1. Retain the existing brain and local interfaces. Offer a separately approved, signed and hash-locked optional CPU worker pack matched to CPython 3.12 x64. Validate wheel availability, transitive DLLs, licenses, installed size, offline conversion and memory on the laptop before packaging. Never resolve model hub IDs or fetch weights automatically. Reject missing or incomplete local directories.
2. On first explicit local selection open one subprocess with private inherited pipes, no listening socket, no disk recordings and no inherited service keys. Use bounded length-prefixed packets containing version, engine generation, session, segment, revision, monotonic deadline, format and final flag. Keep one model per approved path and configuration. Return ready, capabilities and timing. No warm load at app launch.
3. Use a bounded PCM ring and one replaceable partial. Give final and cancel priority. Drop superseded results at both endpoints. Cancel queued jobs immediately. During blocking native inference ignore stale results, then terminate an unresponsive child after a short measured deadline. Emergency stop closes pipes and terminates the process tree. Never restart audio or resubmit a cancelled segment.
4. Switching models invalidates the generation, drains and shuts down the old worker before loading the next. Confirm process exit and RSS reclamation. On crash report failure, clear buffers, back off and require explicit retry. No cloud fallback. Purge on idle, logout or shutdown.
5. Keep incremental overlapping-window decode distinct from a future provider-native stream. Normalize revisions, language hints and finalization, expose actual capability and label partials non-authoritative. Only a reviewed final enters policy-controlled planning. No change to the native lock.
6. Test with a counting stub across 100 segments, forced worker death, full queue, cancellation during load/decode, stale response after switching and missing weights. Then measure cold/warm time, RSS and Thai/English/mixed word or character errors on consented licensed samples. Compare against persistent local HTTP before choosing a backend.

## Phase 15 first implementation

The optional faster-whisper path now lazily starts one private child per consented listen session. Multiple finals within a hands-free session reuse the model. It closes on session exit and kills an in-flight decode on cancellation. The worker has one bounded WAV request in flight and a bounded UTF-8 response. It does not reuse a model across sessions or load on app startup. The existing CPU configuration, local weights checks and final-only behavior remain. The default package still requires the optional backend to be provided separately.

A deterministic subprocess test sends two segments, verifies process reuse and cancels a blocked third decode. The test substitutes the backend and cannot measure inference time, memory, recognition accuracy or physical Windows behavior. Confirm those on an explicitly configured offline machine. Roll back by restoring the previous voice implementation or using the current local HTTP/fixture routes.
