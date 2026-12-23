# Transcription choices

Select Auto, Thai or English. Auto omits the language hint for real providers. Mixed speech depends on the model. No Thai accuracy or hardware performance has been measured.

| Engine | Setup | Output |
|---|---|---|
| Fixture | No service or key. Ignores spoken words | Scripted partials and final |
| Whisper HTTP | Run a trusted local OpenAI-compatible server. Enter http://127.0.0.1:8080/v1 with its actual port and model ID | Repeated growing WAV segments and final |
| faster-whisper | Optional user installation below | Final per utterance |
| OpenAI cloud | Save OpenAI credentials via AI profiles for https://api.openai.com/v1. Choose an available transcription model. Disable Local only deliberately and approve this audio separately | First completed segment only |

HTTP sends multipart file and model to /audio/transcriptions and expects JSON text. Partial intervals range from 0.3 to 3 seconds. This is chunk-based incremental decoding. No engine here uses native token streaming. Each decode has a 30-second deadline. New speech supersedes unfinished decoding. Long speech is split at about 15 seconds.

For optional CPU inference in a fresh setup run `.venv\Scripts\python.exe -m pip install faster-whisper` only after reviewing dependencies. Supply a trusted complete local CTranslate2 model directory including model.bin and tokenizer.json. Choose a multilingual tiny or small model first and enter its absolute directory as the model. The app requests no weights. Each utterance starts a separate CPU int8 process with four threads, so cold starts and timeouts are possible. This optional installation has not been exercised in CI.

## Desktop · 0.5.0

Voice remains a source of untrusted text. Correct and review a final in AI task. No partial, spoken confirmation or wake phrase unlocks the [engine](DESKTOP_AUTOMATION.md).

## Real-time agent · 0.6.0

The agent consumes speech activity and provisional preview labels. A revised final clears incompatible speculation. A complete final still requires explicit user review and send.
