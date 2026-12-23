# Local capture and review

1. Start with Screen → Synthetic. Add up to eight black rectangles. Enter left, top, width and height as percentages of the captured image. Invalid bounds block startup. Masks are shared across sources, so check their positions every time.
2. On Windows, enable the native capture switch for this launch, refresh monitors and windows and select a source. Window labels use executable, numeric handle, position, size and DPI. Prefer an isolated window with harmless content. Selecting a source does not begin capture.
3. Check local consent and press Start local preview. A red bar appears across pages during capture. The preview decodes the masked and compressed JPEG. Pause & review closes the capture worker and keeps that image for up to 60 seconds from the latest sample. Resume starts a new worker. Stop & erase discards the preview. Minimize stops live capture when the UI receives the minimized state.
4. In AI task, review [all recipients](VISION_MODELS.md) and the image again. Approve one frame explicitly. There is no periodic upload. Use Emergency stop to clear the active plan and review image. A request already sent cannot be recalled.

## Windows scope

The worker uses the pinned WinCapture Windows Graphics Capture backend and physical desktop pixels, including negative origins. It checks for a readable Default input desktop before and after a grab. It requests no elevation and never switches desktops. Changed geometry, lost window identity, unavailable devices and failed privacy checks stop the worker. Refresh and explicitly restart after a change.

Upstream captures by app instance. We require one visible matching window, including its handle, PID, process creation time and rectangle. Multiple visible windows of the same process can make a source unavailable. Monitor mode checks intersecting visible windows. A blocked executable rejects the whole sample. Fixed exclusions include common password managers, credential hosts and ambiguous terminal and frame hosts. Add comma-separated executable substrings in Screen.

These checks cannot reliably identify every sensitive surface, transient overlay or password field. Use test content first. Avoid using monitor capture around sensitive data. A frozen image is a snapshot and cannot detect later changes on the desktop.

## Desktop · 0.5.0

A frozen unmasked window can be reviewed locally through [UI Automation](WINDOWS_UI_AUTOMATION.md). Its image stays subject to the separate vision gate. A refreshed virtual action observation never authorizes real screen input.

## Real-time agent · 0.6.0

A reviewed image binds the agent to one frame. Stop, loss or expiration invalidates its plan. Subsequent virtual observations never automatically capture or transmit another image.
