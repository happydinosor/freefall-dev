# Model configuration

1. Open AI profiles. Configure Decision, Planner and Vision independently. [Preferences persist](CONFIGURATION.md). Verify image capability before using [Vision](VISION_MODELS.md). The older Models page controls offline demo estimates only.
2. For a hosted service deliberately disable Local only. Verify the provider and exact HTTPS base before entering a key. Never put a key in the URL, instruction or model field. Use the masked API key input and Save key. The Windows generic credential is scoped to provider and endpoint. Both roles can share it. Use Remove key at the same endpoint to delete it. On other platforms credential saving is unavailable.
3. Test connection and select a discovered model or enter a manual ID. Review the two destinations in AI task. Sending authorizes both requests in order. Reconfigure explicitly to use another provider. Never send private text to test connectivity.
4. Set optional USD rates per million input and output tokens using current provider pricing. Zero means unknown. A positive spending limit requires both rates and known prior daily costs. The request limit counts model calls, generally two per text task or three with an image. Zero requests blocks inference. Zero spending cap disables cost checks.

## Interpreting metrics

Headers, time to first nonempty text and total stream time are measured in milliseconds. Tokens come from provider usage when both counts are available. Estimated USD equals the sum of each count multiplied by its configured rate divided by one million. No cached, reasoning or other surcharges are modeled. Missing information displays Unknown. Fixture timing is measured but no provider tokens are billed.

The local ledger counts each model invocation before dispatch. Session totals cover the current brain process. Daily totals use the local calendar date across restarts. Discovery and fixtures are excluded. Failed or cancelled calls can leave unknown costs. A positive cap then blocks later inference that day. Preflight estimates use prompt bytes plus 512 for framing and 256 output tokens. This estimate cannot guarantee an invoice ceiling. Set hard limits with your provider. Local only resets to enabled on restart.

## Voice · 0.4.0

Speech decoder settings live on Voice. Configure OpenAI vault access separately for hosted transcription. Local model size is selected by the weights directory. See [speech setup](SPEECH_TO_TEXT.md).

## Desktop · 0.5.0

Model selection has no effect on execution profile, application permissions or confirmations. Model-generated shortcuts and coordinates are outside the wire allowlist.

## Real-time agent · 0.6.0

See [model routing](MODEL_ROUTING.md) for interval, request and context bounds. Per-task limits include the optional vision stage. Existing daily costs are shared across tasks.
