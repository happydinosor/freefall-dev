# First launch · เริ่มใช้งานครั้งแรก

1. Choose English or ภาษาไทย and Dark or Light. Review the capture, local-only and physical control boundaries.
2. Leave Fixture selected to work offline. The optional profiles page reuses [model settings](MODEL_CONFIGURATION.md). For a trusted local service enter its literal loopback endpoint. Remote credential setup requires an explicit change to local-only. Only enter a key in the masked field. A connection test contacts the displayed destination. Skip it to stay offline.
3. Check brain status. Optionally select Detect local capabilities for local hardware and port probes. Select Run offline demo or Finish. The demo opens simulated Notes. Setup returns to local-only. No screen, microphone, global monitor or native control starts.

เลือกภาษาและธีม ใช้ Fixture เพื่อทดลองโดยไม่ต้องมีบัญชี ขั้นตอนตรวจระบบเป็นตัวเลือก กด “เริ่มสาธิตออฟไลน์” เพื่อเปิดโน้ตจำลอง ระบบไม่เปิดไมโครโฟนหรือจับภาพอัตโนมัติ

The first successful finish writes welcome-v1.done in the active data folder. Remove only that marker while closed to repeat setup. Settings schema 2 is unchanged. If the marker cannot be saved, check directory permissions. Original offline scenarios remain usable while the brain is offline.

![English welcome on a synthetic Linux display](first-run-linux.png)

This preview is from Linux. Check Windows font rendering and both languages on the laptop.
