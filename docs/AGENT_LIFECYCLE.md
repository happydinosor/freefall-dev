# Agent lifecycle

Idle → Listening or Understanding → Planning → Observing → local decision → proposal → optional Awaiting confirmation → Simulating → Verifying. After a verified step the reducer observes again and enters Replanning for the next permitted intent. Each step uses the original desktop engine and a newly issued action. A failed comparison, dialog or missing observation ends the plan.

Pause holds simulated progression. Deadlines continue and approval expires. During provider calls use Stop and submit a fresh task. Voice input has separate capture controls. A speech onset cancels current work before the new draft. A changed final discards the tentative hint. Review is required even for complete speech. Detection of address and incomplete phrases is heuristic. Unclear wording requires manual correction.

The timeout fixture enters Recovering once. Live errors require manual recovery. Session replacement creates a new generation. Completed, Cancelled, Emergency stopped and Error clear pending work. No automatic resumption. The 90-second agent deadline and existing 30-second proposal lifetime apply independently. A voice review session allows 120 seconds. Emergency stop also cancels model transport, capture, speech, local accessibility review and the safety monitor. Already transmitted data cannot be recalled.
