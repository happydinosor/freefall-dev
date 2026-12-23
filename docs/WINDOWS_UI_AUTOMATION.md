# Local UI Automation review

The Windows-only read feature is off at startup. For H14 use a standard account with one harmless test window. Enable native capture on Screen, select that window, grant local consent and freeze a review. UIA is unavailable for monitors or masked images because names could reveal concealed content. Never remove a needed mask to enable this test.

Choose Observe only in Permissions and consent to one read. Switch to the same foreground window within three seconds. Return to inspect the local results promptly. The worker checks the normal desktop, original handle, process creation time, geometry, exclusions and foreground before and after reading. It skips password subtrees, other processes and offscreen elements. It follows the UIA control view up to 96 nodes and depth eight. Names are clipped. An asterisk marks keyboard focus. Roles, screen bounds and Invoke, Value, Toggle, SelectionItem and Scroll availability are descriptive. No value reads or pattern execution occur.

Review rows alongside the vision summary for the same frozen frame when available. They are separate samples and can disagree. The UI clears the association on frame loss, stop or after 15 seconds. UIA strings are untrusted, memory-only and never appended to model prompts. A slow COM call may outlive cancellation. Late results are discarded. Custom controls, protected surfaces and nonstandard password widgets may expose incomplete or misleading metadata. Do not test with secrets.

## Real-time agent · 0.6.0

The reducer accepts observation IDs only. UIA remains an independent read in Observe only. Switching to Simulation never grants access to UIA names or patterns.
