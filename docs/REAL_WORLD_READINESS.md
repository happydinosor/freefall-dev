# Readiness decision

**No-go for unsupervised work or production claims. Go for supervised validation of isolated functions.** Even perfect live models cannot express arbitrary edits with this protocol. The optimistic helper is a four-effect simulator with real transport and a manual input bridge.

| Provisional goal | Evidence | Decision |
|---|---|---|
| UI within 50 ms | 23 of 24 heading changes below 50 ms, max 90.89 | Typical sample passes, strict bound missed |
| Speech detection within 150 ms | Six synthetic onsets max 138.65 | Synthetic pass only |
| First partial within 500 ms | Six synthetic partials median 536.57, interval configured 400 | Miss even in fixture |
| Initial response within 1 s of speech end | Human handoff, no automatic provider request | Disconnected, no valid measure |
| Simple proposal within 1.5 s | Consecutive loopback pair max 1,034.90 ms | Mock preview only, live unknown |
| Internal interruption within 200 ms | 573 ordered cancel/pong max 163.275 ms | Local transport sample only. No global input timing |
| Idle CPU around 3% or less | Xvfb process pair 8.6% one core | Miss in sampled environment |
| Startup around 5 s | Fresh child pong max 233 ms, app self-test max 422 ms | Proxy passes, Windows first usable UI pending |
| No repeated model initialization | Five model construction requests in five mocked decode calls | Design fails |

## Laptop validation

Use the unchanged tagged baseline, verify package hashes, follow [the stage guide](PHYSICAL_TEST_GUIDE.md) and preserve the native lock even after success. On December 28 or later, record build and driver versions, actual memory, cold/warm UI readiness, idle CPU and frame tails on AC and battery. Start offline. Check bilingual wizard and profile restore, denied confirmation, emergency stop and absence of auto-resume. Test local-only model discovery and approved local inference separately. Verify actual vault round-trip only with synthetic disposable data. Then use individual consent for mic, TTS, screen and UIA. Compare prompt-to-proposal, end-of-speech, partial accuracy and interruption across languages. Run 15 minutes, one hour and longer only if stable. Stop on wrong destination, hidden capture, failed cancellation, unexpected input or instability. Skip cloud testing without separate approval and spending limits.

The [remediation plan](REMEDIATION_ROADMAP.md) preserves the future overlay, teaching, annotations, streaming, local AI, provider choice and integrations without claiming parity. Current work changes no app feature.
