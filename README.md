# Freefall Windows Agent · 0.6.5.1 development

[Provider simulation](docs/GENUINE_AI_INTEGRATION.md) · [Test results and UI evidence](docs/PHASE14_TEST_RESULTS.md)

Use the development build 0.6.6-dev.1 with synthetic content. The hardware candidate remains v0.6.5-rc.1. Choose decision and planner models under AI profiles for text or reviewed voice. Raise the request cap to five for the two-style header example. Results are limited to the in-memory workspace.

**เริ่มทดสอบ** ตั้งโมเดลตัดสินใจและวางแผนในโปรไฟล์ AI เปิดโหมดเฉพาะในเครื่อง ตั้งเพดานคำขอเป็น 5 แล้วลอง “ช่วยจัดหัวตาราง Excel ให้เป็นตัวหนาและใช้สีพื้นหลังสีฟ้า” ในหน้างาน AI ยืนยันตัวหนาและพื้นหลังแยกกัน งานนี้เปลี่ยนเฉพาะตารางจำลอง

[Phase 13 functional audit and evidence](docs/FULL_SOURCE_AUDIT.md) · Supervised simulation only. Native execution remains locked.

[Hardware-validation candidate](docs/RELEASE_CANDIDATE.md) · [เริ่มใช้งานภาษาไทย](docs/QUICK_START_TH.md) · [December 28 guide](docs/PHYSICAL_TEST_GUIDE.md)

[Stress dashboard and results](docs/STRESS_TEST_RESULTS.md) · [Release gates](docs/RELEASE_READINESS.md)

[Performance Center](docs/PERFORMANCE_PROFILES.md) · [Measured results and regressions](docs/BENCHMARK_RESULTS.md)

[Install on Windows](docs/INSTALLATION.md) · [First run](docs/FIRST_RUN_SETUP.md) · [Portable data](docs/PORTABLE_MODE.md) · [Recovery](docs/UPDATE_AND_ROLLBACK.md)

Extract the entire portable ZIP and open Freefall.exe or use the per-user installer. This unsigned preview includes Python. Keep Fixture profiles to work offline without accounts or hardware.

A bilingual Rust desktop client with a local Python brain. A decision model reviews your instruction, a planner proposes one virtual operation per observation and the client verifies the objective independently. **Desktop actions remain simulated. Windows capture is real when enabled. Hosted models can receive approved content and incur fees.**

## Security and reliability review

Read the [audit](docs/SECURITY_AUDIT.md), [open risks](docs/SECURITY_FINDINGS.md) and [Windows setup](docs/WINDOWS_SETUP.md). Approve each simulated draft separately. Emergency stop disconnects the brain and clears pending work. Review data destinations before starting any new task. The Windows prototype remains unsigned and physical validation is pending.

## Real-time agent · 0.6.0

Open Real-time agent and run Voice · editor and greeting. Observe two verified virtual changes. No keys or hardware are required. Use AI task for explicitly reviewed voice, text or image requests.

![Real-time dashboard on Linux](docs/realtime.png)

[Thai light theme](docs/realtime-thai.png) · [Guide](docs/REALTIME_AGENT.md) · [Lifecycle](docs/AGENT_LIFECYCLE.md) · [Events](docs/EVENT_PROTOCOL.md) · [Context](docs/WORKING_CONTEXT.md) · [Routing](docs/MODEL_ROUTING.md) · [Benchmarks](docs/END_TO_END_TESTING.md)

## Desktop automation · simulation only

Try Permissions → Type สวัสดี Hello → Run virtual test. Check the verified result. Repeat with Window moved to see the stale-target rejection. Native control is locked pending physical validation and separate approval. Global safety monitoring and local accessibility review are optional Windows features.

![Virtual typing verified on Linux](docs/permissions.png)

[Thai light theme](docs/permissions-thai.png) · [Engine](docs/DESKTOP_AUTOMATION.md) · [Permissions](docs/PERMISSIONS.md) · [Stop controls](docs/EMERGENCY_STOP.md) · [Windows checklist](docs/WINDOWS_VALIDATION_CHECKLIST.md)

[Windows setup and download](docs/WINDOWS_SETUP.md) · [User guide](docs/USER_GUIDE.md) · [Troubleshooting](docs/TROUBLESHOOTING.md)

## Voice intelligence

Open Voice → Synthetic tone → Fixture → Start transcription. Review the final in Voice. Submitting requires two configured text roles. No microphone, weights or keys required. Voice recording and speech output are opt-in. Hosted audio fees are separate.

![Synthetic draft on Linux](docs/voice.png)

[Input](docs/VOICE_CAPTURE.md) · [Transcription](docs/SPEECH_TO_TEXT.md) · [Speech](docs/TEXT_TO_SPEECH.md) · [Voice privacy](docs/VOICE_PRIVACY.md) · [Diagnostics](docs/DIAGNOSTICS.md)

## Screen intelligence

Capture starts off. Try Screen → Synthetic, add a mask and consent to local preview. Pause and review the image before opening AI task. Keep all three roles on Fixture for a scripted test. Select Four steps and approve a local drill with a single JPEG. Each simulated draft requires separate approval.

![Masked synthetic preview on Linux](docs/screen-preview.png)

[Capture](docs/SCREEN_CAPTURE.md) · [Vision profiles](docs/VISION_MODELS.md) · [Performance](docs/PERFORMANCE.md) · [Configuration](docs/CONFIGURATION.md) · [Windows checklist](docs/WINDOWS_VALIDATION_CHECKLIST.md)

## First run

Start Freefall.exe from the extracted package. Keep Local only enabled and all AI profiles on Fixture. On AI task choose the isolated Draft drill and run it. The drill ignores the text box. Confirm or deny the preview. No credentials are needed for fixtures. Overview still runs the six original demos even without Python.

![Independent approval for step four](docs/vision-plan.png)

[Earlier Thai light theme](docs/ai-thai.png) · [Providers](docs/PROVIDERS.md) · [Model configuration](docs/MODEL_CONFIGURATION.md) · [Privacy](docs/PRIVACY.md)

## Development

Clone with submodules. Use stable Rust, install requirements.txt in a Python 3.12 virtual environment and run cargo run --locked from the project root. See [tests](docs/TESTING.md), [architecture](docs/ARCHITECTURE.md), [security](docs/SECURITY.md), [project state](docs/PROJECT_STATE.md), [roadmap](ROADMAP.md), [changelog](CHANGELOG.md) and [contributor instructions](AGENTS.md).

[Freefall](docs/UPSTREAM_ANALYSIS.md) is [MIT licensed](docs/UPSTREAM_LICENSE.txt), Copyright (c) 2026 Freefall contributors. See [Noto Sans Thai notices](assets/NOTO-LICENSE.txt). Our [version](VERSION) is independent of upstream.

For the H23 virtual sheet test from Editor, allow four requests for bold or five for bold and blue. See [Portable cleanup](tools/windows/README.md).

H15.1 · [Ollama structured output and physical retest](docs/PHASE15_1_TH.md) · development only.

H15.2 · [Planner diagnostics and isolation](docs/PLANNER_ISOLATION.md) · [Thai benchmark guide](docs/PLANNER_BENCHMARK_TH.md). Physical acceptance pending.

H15.3 · [Opt-in Ollama D and P](docs/PHASE15_3_TH.md), default C unchanged.

[H15.4 · Hybrid planner and review deadlines](docs/PHASE15_4_TH.md) · opt-in local simulation, physical acceptance pending. Roll back to the separate 3c7b656e folder.
