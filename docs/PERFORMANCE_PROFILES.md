# Performance Center · 0.6.3

Open Performance after setup. End running tasks, voice and capture before changing performance settings. Select a preset or move the sliders to customize. Custom recalls the last nonpreset combination in this process. On a fresh install the defaults are Balanced. Existing screen preferences are respected, so an upgraded installation can show Custom. Screen FPS and edge persist through schema 2. Other tuning controls are session settings. No performance option grants capture, transmission, confirmation or execution authority.

| Setting | Eco | Balanced | Performance | Custom range |
|---|---:|---:|---:|---:|
| Capture ceiling in frames/s | 1 | 2 | 5 | 1–5 |
| Image long edge in pixels | 640 | 960 | 1280 | 320–1280 |
| Partial speech interval in seconds | 1.2 | 0.6 | 0.35 | 0.3–3 |
| Pending audio blocks | 16 | 25 | 25 | 8–25 |
| Combined task and layout characters | 4096 | 8000 | 8000 | 512–8000 |
| Idle repaint interval in ms | 800 | 500 | 200 | 150–1000 |
| Voice and AI workflow overlap | No | Allowed | Allowed | Toggle |

Active tasks, monitoring, screen and voice use a faster 80 ms repaint request. Input may cause earlier rendering. This is a scheduling hint. Delays are possible. Camera and microphone activation, JPEG approval interval, daily spending and stage limits are independent. The small audio buffer reduces queued history at the cost of earlier overflow. A full buffer aborts recognition. More FPS and higher resolution can raise memory, network and battery use.

The request spacing slider covers 100–5000 ms and the task budget is 0–3 model stages. Review daily request and price limits in AI profiles. The optional literal route is off by default. See [routing](MODEL_ROUTING.md).

## Read the measurements

The queue counter covers the 32-entry session reducer only. Frame rate is reciprocal spacing of the last two returned samples, including duplicates. Frame processing time uses whole milliseconds. Last known counts may remain after a task. First heartbeat includes UI polling. Reducer stop measures synchronous cancellation in Rust. Select the CPU and memory section and explicitly sample local capabilities for host CPU and brain RSS. No process-wide polling runs by default. Null and dashes mean unavailable. Fixture elapsed times include synthetic delay. Reported tokens and calculated cost depend on provider data and prices.

Export timing snapshot writes performance.json in the [active data folder](PORTABLE_MODE.md). Only allowlisted numeric measurements, version, busy status and fixed role labels are selected. No prompt, destination, path, credential or media is included. Export replaces the previous snapshot. This is not a complete benchmark history.

![English dark theme, synthetic Linux display](performance-linux.png)
![Thai light theme, synthetic Linux display](performance-thai-linux.png)
