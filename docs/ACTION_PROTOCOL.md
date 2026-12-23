# Internal action schema v1

The wire language for AI remains the four exact dry-run commands in cases.tsv. The local builder converts an accepted intent to a typed Action. The schema in src/desktop/mod.rs denies extra fields. It does not expose a network dispatch endpoint. Example from a synthetic session follows.

```json
{
  "version": 1, "session": 1, "id": 1, "observation": 1,
  "kind": "Type", "parameters": "Greeting",
  "target": {
    "app": "Editor", "hwnd": 10, "pid": 42, "created": 1, "element": 7,
    "window": {"x": -1200, "y": 80, "w": 960, "h": 640},
    "bounds": {"x": -1130, "y": 170, "w": 740, "h": 340},
    "dpi": 144, "display_epoch": 1
  },
  "risk": "Routine", "confirmation": false, "expires_ms": 30010, "expected": "Typed"
}
```

IDs are monotonic within the owning session or observation stream. The simulation clock is elapsed milliseconds since UI startup. Proposals expire after 30 seconds. Matching fields alone confer no authority. The engine requires exact equality with the single issued proposal, a current matching observation and a valid local permission snapshot. Risk, parameters and expected effect are derived locally. Draft requires one explicit confirmation. Greeting expands to fixed multilingual text. No arbitrary payload, credential, payment, file mutation, privilege or settings command exists.

Coordinates are signed physical pixels. Map a monitor or window origin plus a nonnegative DIP offset scaled by DPI / 96. Reject overflow, display gaps, ambiguous overlaps and right or bottom edges. The simulator uses two fixed displays and a stable element on the left display. Never replay its coordinates on Windows.

## Real-time agent · 0.6.0

A proposal event contains one typed intent. Only the local engine can issue the action with a new observation and action ID. Transport request, session, event and action IDs serve separate purposes.
