# One observed turn at a time

Session::start_dynamic allocates a fresh in-memory workspace and objective. Each Session::next_turn sends the current observation, objective, verified history, satisfied flags, permission scope and unique ticket. The first call uses decision then planner. A reviewed image adds one vision request on the first turn only. Subsequent turns ask only the planner. The selected providers can receive user text and synthetic workspace values. Image-derived layout is untrusted and never grants permission.

Session::provider_reply validates one operation. No future operations are queued. Session::advance_dynamic checks the policy and captured snapshot again, simulates one change and separately checks the next observation. Only then can a new turn be requested. For example, a sheet may need focus, a range selection and then two styles. The test endpoint chooses different style orders. A dialog can require a fresh observation and a separately approved dismissal. Changing position, selection, content or focus invalidates a pending snapshot. Missing targets must be reopened when permitted or the operation stops. A mismatch after applying a change stops as uncertain instead of guessing.

## Limits and cancellation

- The request cap spans the objective, with an absolute maximum of 16. Each provider call retains the existing spacing, cost and daily checks. The request stage cap defaults to three. The workspace and instruction share the selected context limit.
- At most two refresh retries, up to 16 attempts, policy action limit (eight by default), at least 200 ms between effects (300 default), 30-second ticket and at most 90 seconds per objective. Provider errors stop the task. Retry is explicit.
- Request IDs reject late packets. Session generation, action ticket, cancellation token, observation equality and live permission checks guard the effect. Pause never extends deadlines. Emergency clears pending work, disconnects the child and erases the virtual workspace. No retry restores a task. External work already transmitted may still be processed or billed.
- The dynamic path advances on application ticks. Provider calls happen outside the UI thread. The old scripted reducer retains its pacing. No free-running native loop exists.
