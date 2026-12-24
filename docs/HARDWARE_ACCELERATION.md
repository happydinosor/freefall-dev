# Hardware readiness

Windows 11 x64 on Ryzen AI 7 350 and Radeon 860M is the intended validation system. The device is unavailable until December 28, 2026. Use [diagnostics](DIAGNOSTICS.md) to sample host CPU, available RAM, GPU names and display bounds. Detection alone cannot validate a driver, compute backend, power draw or usable model size.

Resampling, JPEG conversion and local energy VAD use the CPU. WGC and rendering have their own Windows graphics prerequisites. Optional local faster-whisper uses the existing CPU path with separately installed weights. The program neither downloads weights nor selects GPU, NPU, system power modes or Windows scheduling policy. Third-party model servers can have independent acceleration settings. None were validated. Keep Fixture available and start with Balanced or Eco. On high pressure reduce resolution and FPS before attempting larger local models.
