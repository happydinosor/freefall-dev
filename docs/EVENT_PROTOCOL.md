# Internal event protocol v1

Rust owns the single-consumer reducer in src/realtime.rs. Envelope carries version, session generation, correlation sequence, monotonic issue and expiry times in milliseconds, and a typed Event. The authenticated Python bridge retains its own task and voice request IDs. Its transport timestamps are separate from the reducer clock. Protocol v1 here is internal and grants no WebSocket client an action endpoint.

| Priority | Delivery |
|---|---|
| 0 | Emergency and shutdown cancel the token and clear pending work |
| 1 | Interrupt, correction, cancel and provider error |
| 2 | Relevant screen and UI observation identifiers |
| 3 | Audio activity, provisional and final hints, vision association, decisions, proposals, execution, verification and lifecycle signals |

FIFO within a priority. High priority can displace lower priority. Coalesce queued audio activity, screen, UI and partial updates by type. Accept any first correlation ID, then require a strictly increasing sequence within the session. Delivery can still reorder priorities. Reject wrong versions, replaced sessions, future timestamps, elapsed deadlines and cancelled tokens. Queue capacity is 32. A rejected internal enqueue fails closed. Old sessions have separate queues and cancellation tokens.

Confirmation requests and stage notifications can be recorded immediately on the owner thread. Stop controls bypass ordinary queued work. PCM stays in the Python callback queue with monotonic timestamps. The Rust audio event represents activity metadata only. Inbound and outbound bridge capacities are 128 and 32. Inbound saturation closes the transport. An outbound send may wait on the transport thread. Timed UI updates and OS scheduling can delay delivery.
