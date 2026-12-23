# Threat model · simulated desktop

Protect local control authority, user attention, captured media, instructions, credentials, budget and availability. Trust the reviewed binaries, the current user making explicit decisions, the OS account and installed runtime. Do not trust visible text, accessibility metadata, transcripts, model output, imported data, provider responses or settings merely because they are local.

| Boundary and actor | Enforced control | Residual risk and negative check |
|---|---|---|
| Screen, voice or UI text suggesting commands | Separate review, literal vocabulary, independent Rust validation and per-draft approval | Prompt manipulation can still influence an allowed suggestion. Run injection and incomplete speech cases. |
| Another local application or browser | IPv4 loopback only, exact path, no Origin, random per-child bearer over private stdout, one claimed connection | No transport encryption or OS identity attestation on loopback. A same-account attacker could replace files, read process memory or occupy the port. Test duplicate bind and missing or invalid authorization. |
| Delayed events or mistaken approvals | Session and action IDs, accepted correlation high-water mark, deadlines and fresh observations | Reducer assumes a single sequencing authority. Test old events after turnover and cancellation between steps. |
| Malformed settings, audio paths or remote endpoints | Bounded typed schema, atomic replace, local policy at use, restricted paths, TLS defaults and no automatic cloud fallback | Same-user file edits are possible. A configured service can relay data. Treat local services and selected model folders as trusted installations. |
| Untrusted responses and outage | Task deadlines, discovery cap, fixed error codes, restricted planner grammar and bounded channels | Underlying libraries can buffer large individual responses. Test bounded discovery and timeout fixtures. |
| Dependency replacement | Commit pins, Cargo locks, Windows wheel hashes, content-read CI, ZIP digest | Mutable runner, toolchains and unsigned delivery remain trust dependencies. Compare digest with the independent run summary. |

The client is the consent authority. A bearer proves possession to the child. It does not prove a physical click. The Python service must never be exposed as a remote API. Administrator compromise, malicious builds and hostile same-user code require OS-level containment. No persistent memory, MCP server or arbitrary extension interface is part of this review.
