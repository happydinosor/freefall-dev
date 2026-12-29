# Structured virtual actions v2

The WebSocket remains the authenticated Freefall v1 transport. AI task adds a turn object to simulation.configure before input.text.append. The local reducer issues a ticket at dispatch. The model supplies only one operation per turn. Python decodes one complete JSON object with duplicate-key rejection, rejects truncation and wraps the operation with the original ticket. Rust rejects unknown fields and derives the target and expected postcondition locally. A complete internal Proposal looks like this.

```json
{
  "ticket": {"version":2,"session_id":12,"objective_id":12,"observation_id":3,"action_id":3,"expires_ms":34250},
  "action": {"op":"format","range":"A1:D1","style":"bold"},
  "target":"sheet/A1:D1",
  "expected":{"op":"format","range":"A1:D1","style":"bold"}
}
```

One objective per session. IDs are scoped to the process and session. Action IDs count attempts including refreshes. Times use the local monotonic session clock in milliseconds. The provider cannot set authority, expected evidence, target identity, risk, expiry or confirmation. The expected operation describes the predicate read by Workspace::satisfies. A fresh observation must prove the effect.

| op | Parameters and boundaries |
|---|---|
| open, focus | app is editor, sheet or files |
| select, click | element is title or body |
| write, edit | text of 1–300 characters after nonblank check, no control characters or bidi overrides. edit also takes paragraph 1 or 2 |
| scroll, read | signed nonzero lines within ±20 for scroll. No parameters for read |
| range, format | range is a cell or ordered rectangle in A1:D8. format also takes style bold or blue |
| set | cell and bounded string value. No formula interpreter |
| navigate, rename | folder Documents or Reports. rename takes from and to as plain labels, max 180 bytes, no traversal or overwrite |
| dismiss | current synthetic notice only |
| clarify, unsupported, refuse, refresh, cancel, complete | no fields beyond op. No arbitrary questions or provider prose displayed |

Review src/workspace.rs, src/dynamic.rs and tests/dynamic.rs together. Every edit, rename, set, format and dismissal requires an individual local approval. Ask-all can add approvals. Other operations still require exact objective relevance, current simulation policy, permitted application and action kind, valid time, matching session and observation. A change between approval and application invalidates the approval. No OS adapter consumes this type. The v1 four-token parser remains for isolated drills and old tests.
