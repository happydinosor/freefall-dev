# Troubleshooting

| Symptom | Check |
|---|---|
| Capture blocked | Check the active desktop, exclusions, geometry and masks. Refresh sources and consent again. Never elevate. |
| Image send disabled | Pause a fresh frame, enter an instruction, wait for the interval and verify the brain is online. |
| Vision rejected | Verify image capability, exact model ID and local-only destination. See [vision](VISION_MODELS.md). |
| Brain offline | Close other Freefall instances. Check port 18765, runtime/python.exe and the complete extracted folder structure. Automatic recovery pauses after three failed starts. Use Retry connection after addressing the cause. The six Overview demos still work. |
| Connection test fails | Verify /models support and the base path. Use 127.0.0.1 instead of localhost. Check server status and manual ID. |
| Key rejected | Verify destination and account access. Re-save in the masked field. Never attach keys to bug reports. |
| Request blocked | Check Local only, endpoint syntax, model ID and daily caps. Credentials cannot override policy. |
| Rate limit or timeout | Wait for the provider quota window or check local model loading. The task deadline is 90 seconds. No automatic fallback. |
| Invalid output | Only exact compact JSON proposals are accepted. Explanations, markdown and extra fields fail closed. Select a model that follows structured instructions. |
| Unknown cost | Check both per-million rates and provider usage support. See [limits](MODEL_CONFIGURATION.md). |
| Window fails to open | Check local OpenGL driver support and organization policies. Do not bypass Windows protections. |

Report commit, OS version, selected provider family and sanitized status only.

## Voice · 0.4.0

For silence or device errors see [input](VOICE_CAPTURE.md). For provider errors try Fixture, verify the endpoint and model folder and use a shorter phrase. For missing voices use text. Check [diagnostics](DIAGNOSTICS.md) before reporting an issue.

## Desktop · 0.5.0

For Blocked check app and action permissions. For Stale or Uncertain inspect the state and start a new test. For UIA failures check window identity and the local consent requirements. Keep native control locked and never elevate to fix access errors.

## Real-time agent · 0.6.0

For duplicate requests wait out the configured interval. For budget errors check both the task limit and daily ledger. For changed, expired or uncertain observations start a new reviewed run. Reconnect the brain before resubmission. Never disable Windows protections.
