# Local diagnostics

Open Debug console with the brain online and click Detect local capabilities. The report contains platform and architecture, logical CPU count, sampled system load, total RAM, brain memory, Python version and core import status. Windows probes include WMI video controller count, WASAPI input count and Credential Manager module presence. Screen information reports build support only. No permission, credential write, capture or inference is tested. Null means unknown.

A successful report demonstrates a brain round trip at that moment. TCP checks on 127.0.0.1 ports 11434 and 1234 do not establish service identity or model readiness. If offline, run setup.cmd and check port 18765 first.

Export writes %LOCALAPPDATA%\Freefall\diagnostics.json, replacing any previous report. Only fixed fields and aggregate counts are generated. No raw driver output, paths, names, keys, prompts, audio or images are included. Inspect before sharing. Remove the file when done.

## Desktop · 0.5.0

Permissions shows synthetic HWND, element, position, DPI, observation number, outcome and gate status. The export excludes accessible names and window handles. Presence of the Windows monitor option is not a successful hook test.

## Real-time agent · 0.6.0

Real-time agent reports queued events, peak depth, coalesced events, latest queue delay, observations and verified results. Debug console contains sampled resource indicators. See [measurement scope](END_TO_END_TESTING.md).
