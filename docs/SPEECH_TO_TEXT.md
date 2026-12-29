# Transcription choices

Select Auto, Thai or English. Auto omits the language hint for real providers. Mixed speech depends on the model. No Thai accuracy or hardware performance has been measured.

| Engine | Setup | Output |
|---|---|---|
| Fixture | No service or key. Ignores spoken words | Scripted partials and final |
| Whisper HTTP | Run a trusted local OpenAI-compatible server. Enter http://127.0.0.1:8080/v1 with its actual port and model ID | Repeated growing WAV segments and final |
| faster-whisper | Optional user installation below | Final per utterance |
| OpenAI cloud | Save OpenAI credentials via AI profiles for https://api.openai.com/v1. Choose an available transcription model. Disable Local only deliberately and approve this audio separately | First completed segment only |

HTTP sends multipart file and model to /audio/transcriptions and expects JSON text. Partial intervals range from 0.3 to 3 seconds. This is chunk-based incremental decoding. No engine here uses native token streaming. Each decode has a 30-second deadline. New speech supersedes unfinished decoding. Long speech is split at about 15 seconds.

## Optional local CPU engine

The Windows portable build starts Brain with its bundled `runtime/python.exe`.
The default package does not bundle faster-whisper. Installing it into a system
Python or a separate virtual environment does not change what the packaged app
can import. For development builds using the repository's `.venv`, install the
optional engine there only after reviewing its dependencies. Use a trusted
complete local CTranslate2 model directory with `model.bin` and `tokenizer.json`.
The worker uses CPU int8 and does not download weights.

Phase 15 reuses the loaded model for finals within one listening session.
Hands-free mode can exercise multiple finals. A push-to-talk session that stops
after one final will start a new worker on the next session. The worker closes
on session exit and is killed on cancellation during inference.

### Physical verification

With a development build and an already configured local backend, first verify
the Fixture audio path. Then use licensed or synthetic WAV fixtures to verify
the faster-whisper route without microphone capture. Record the exact build,
engine, model and any dependency error. For warm reuse, use two separated
utterances in one consented session and record the first and second final
latencies. Also stop during inference and verify no transcript arrives after
cancellation. Report the environment and separate actual recognition from
subprocess fixture results.

## Desktop · 0.5.0

Voice remains a source of untrusted text. Correct and review a final in AI task. No partial, spoken confirmation or wake phrase unlocks the [engine](DESKTOP_AUTOMATION.md).

## Real-time agent · 0.6.0

The agent consumes speech activity and provisional preview labels. A revised final clears incompatible speculation. A complete final still requires explicit user review and send.
