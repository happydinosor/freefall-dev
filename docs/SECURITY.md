# Security boundary · 0.6.1

AI task may contact approved providers. See [privacy](PRIVACY.md). Local only defaults on. The Python child accepts one authenticated session and rejects browser origins. Host access by other processes under the same user remains a risk. No provider fallback is automatic. Cancellation invalidates outstanding request IDs. Invalid model output cannot enter the executor.

See [current audit](SECURITY_AUDIT.md). Approvals must match session, action and deadline.

## Screen tasks

Require local consent before capture and a separate review click for each image. Capture is independent of inference. Stop on missing filters or ambiguous window identity. Visible text and descriptions are untrusted data. No screen content belongs in history or logs. Verify the immutable frame ID at plan receipt and invalidate work on loss or expiry. Each simulated draft waits for a separate local decision. See [known limits](SCREEN_CAPTURE.md).

## Original offline demos
The demo has no live mode selector, provider requests, input injection, real capture, credentials or tool execution. A fixed in-memory fixture supplies each proposal. Only open:notes, type:hello, go:documents and send:sample are recognized exactly. Unknown, chained, elevated or ambiguous proposals fail closed. Screen bytes and voice text cannot produce actions. Metrics are synthetic.

Only the current waiting generation can approve its single pending action. A draft always waits for a local click. Denial, Stop and Emergency stop discard the pending action. There is no retry worker. The demo has no external side effects even after approval. Upstream drive refusal and native protections are unchanged. Escape is local to the window. No global hook is installed by default. See [optional Windows monitoring](EMERGENCY_STOP.md).

The event buffer contains no raw prompts, frames or transcripts. Do not enter credentials. This is a functional simulation boundary, not a sandbox for running arbitrary code.

## Requirements before any live implementation

### Security requirements

These are acceptance criteria for future work. Phase 1 has no running agent.

## Consent and data

- Start every session in dry-run with devices off. Simulation forbids real input, tool writes and external actions. Capture and network disclosure need separate permission even in dry-run.
- Before the first sample show source, scope and each recipient, including speech and decision services. Require affirmative consent again on changes. Keep screen and microphone indicators visible throughout use. Stop capture if indicators disappear. No hidden recording or retained media.
- Prefer a single app. Preserve upstream exclusions and password filtering. Stop on ambiguous identity, scope loss or elevated targets. Never request elevation to regain control.
- Use Windows Credential Manager under the current account. Persist only references in settings. Resolve secrets only for the selected adapter, never in source, arguments, prompts, logs or fixtures. Restrict local services to loopback, authenticate the peer and reject unexpected origins. Local processes under the same user remain a risk.
- Log redacted status codes and timings only. Exclude screen content, window titles, transcript text, typed values and tokens. Clear transient buffers on stop.

## Action policy

Treat page text, speech transcripts, model outputs and tool responses as untrusted proposals. Preserve upstream deny rules. A confirmation cannot override a denial. Block unknown actions. Deleting files, real sends, payments, credential entry, privilege changes and security changes are prohibited. No confirmation can unlock them. Show exact target, effect and recipient. Bind approval to the session, action arguments and observed target. Expire on timeout, changed focus, cancellation or changed content.

Keep drive disabled. Before any future execution, recheck mode, policy, target, approval and stop state immediately before dispatch. Never let a model approve itself or bypass the gate through shortcuts or tools.

## Interruption

Preserve double Escape and add a visible Stop control independent of model responses. On manual takeover, hook failure, disconnect or stop, invalidate queued work and approvals, release held keys and buttons, halt media and require explicit restart. A late reply must never resume work. Test loss of focus and elevated-window hook limitations before enabling live input.

## Voice · 0.4.0

[Voice consent](VOICE_PRIVACY.md) is separate from image review. Only a reviewed final can populate task input. Stale events, cancelled segments and partial suggestions carry no authority. Speech never confirms a proposal.

## Desktop · 0.5.0

The [action protocol](ACTION_PROTOCOL.md) is issued locally. Both control profiles are locked. Review [stop behavior](EMERGENCY_STOP.md) and [verification](ACTION_VERIFICATION.md) before changes. UIA never invokes patterns or supplies permission.

## Real-time agent · 0.6.0

Only explicitly submitted final text starts provider planning. Partial hints and UI text have no dispatch authority. Actor state and transport generations are independent. Keep the native refusal and the [emergency path](EMERGENCY_STOP.md).
