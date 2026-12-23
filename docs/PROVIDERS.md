# Provider contracts

AI profiles has three independent selectors, including [Vision](VISION_MODELS.md). Fixture uses upstream FakeProvider with a scripted approval and selected preview. It never evaluates instruction semantics. Select real models in both roles for actual reasoning.

| Profile | Protocol | Default base |
|---|---|---|
| OpenAI | Chat Completions | https://api.openai.com/v1 |
| Anthropic | Messages | https://api.anthropic.com/v1 |
| Gemini | streamGenerateContent | https://generativelanguage.googleapis.com/v1beta |
| OpenRouter | Chat Completions | https://openrouter.ai/api/v1 |
| Ollama | OpenAI compatibility | http://127.0.0.1:11434/v1 |
| LM Studio | OpenAI compatibility | http://127.0.0.1:1234/v1 |
| Custom | Chat Completions | Enter the base including any version prefix |

Test connection requests /models. It checks discovery access only. Gemini listings filter out explicitly unsupported generation methods. Other lists may include incompatible models. A successful streamed task provides additional evidence of text support. No inference probes, automatic model substitutions or fallback. The selected providers must accept system and user text, streaming and the adapter's output limit. Some compatible servers lack usage reporting or stream options.

## Ollama on Windows

Install Ollama, start its local server and download a suitable text model using `ollama pull <model-id>`. Run `ollama list`. Choose Ollama in both profiles, test and select the exact locally installed ID. Use a locally running model and disable any cloud routing in Ollama.

## LM Studio on Windows

Install LM Studio, download and load a text model and start its local API server from Developer. Bind only to loopback. Match the displayed port in the LM Studio profile, test and select the returned ID. If discovery is unavailable use the server's exact identifier manually. Keep Local only on. Do not expose either server to your LAN.

## Voice · 0.4.0

Speech uses its own [adapters](SPEECH_TO_TEXT.md). No automatic cross-provider fallback or voice approval is supported.

## Desktop · 0.5.0

No provider receives UIA metadata or direct input privileges. Hosted providers remain outside desktop automation tests. Only the existing four preview intents can enter the local builder.

## Real-time agent · 0.6.0

[Routing controls](MODEL_ROUTING.md) suppress exact repeats, pace outbound requests and validate the full stage limit. Providers never take over retries automatically.
