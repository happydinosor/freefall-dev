# ล้าง Freefall Portable รุ่นทดสอบบน Windows x64

1. เก็บ Freefall-Cleanup.cmd และ Freefall-Cleanup.cs ไว้ด้วยกันนอกโฟลเดอร์ที่จะล้าง ปิด Freefall แล้วดับเบิลคลิกไฟล์ .cmd ต้องมี .NET Framework 4.x พร้อม csc.exe
2. เลือกเฉพาะโฟลเดอร์ Portable เก่าที่มี Freefall.exe และ build-manifest.json ตรวจพาธและ commit ก่อนกด Yes ซึ่งจะย้ายทั้งโฟลเดอร์รวม Data และรายงานไป Recycle Bin หาก Windows แจ้งว่าจะลบถาวรให้ยกเลิก เลือก No หรือ Cancel เพื่อเก็บข้อมูลไว้
3. กู้คืนโดยเปิด Recycle Bin เลือกโฟลเดอร์ที่ย้ายแล้วกด Restore ตรวจข้อมูลก่อนล้างถังขยะ
4. สำหรับรุ่นติดตั้ง ใช้ Settings > Apps > Installed apps และตรวจไฟล์ ZIP หรือ Setup ใน Downloads ด้วยตนเอง รุ่น .ps1 เดิมเป็นเครื่องมือแยกสำหรับเครื่องที่อนุญาตให้รันสคริปต์

ตัวเปิด .cmd ใช้ตัวคอมไพล์ C# ของ Windows โดยตรง ไม่เปลี่ยน ExecutionPolicy สั่ง Freefall-Cleanup.cmd --check เพื่อทดสอบการคอมไพล์โดยไม่เปิดหน้าต่างเลือกโฟลเดอร์
