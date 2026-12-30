# คู่มือทดสอบ Freefall Phase 15 บน Windows

ใช้ Windows CI ของ PR นี้และตรวจว่า commit ใน build-manifest.json ตรงกับ Dev commit ในแอป ฐานฮาร์ดแวร์ v0.6.5-rc.1 อยู่ที่ c37f9f25 และเป็นคนละบิลด์

## 1. เปิด Portable

1. ดาวน์โหลด artifact Windows x64 จากหน้า Actions แตก ZIP ชั้นนอก
2. ใช้ PowerShell รัน `Get-FileHash -Algorithm SHA256 .\Freefall-0.6.6-dev.1-Portable-x64.zip` แล้วเทียบกับไฟล์ .sha256
3. แตก Portable ลงโฟลเดอร์ใหม่ สร้างไฟล์ว่าง portable.flag ข้าง Freefall.exe ก่อนเปิด
4. ตรวจ Brain online คง Local only และ Simulation ปิดไมค์และการจับภาพจริง

## 2. ตารางและผลเอกสาร

1. ใน AI profiles เลือก Ollama `http://127.0.0.1:11434/v1` ทั้ง Decision และ Planner เลือก qwen3-vl:2b-instruct ตั้ง request cap = 5 และใช้ Send text only
2. ส่ง “ช่วยจัดหัวตาราง Excel ให้เป็นตัวหนาและใช้สีพื้นหลังสีฟ้า” ตรวจเป้าหมายและอนุมัติแต่ละรูปแบบแยกกัน ตรวจทั้ง A1:D1 ก่อนนับว่าผ่าน หากหยุดให้เก็บ role, ข้อความสถานะ, HTTP status ถ้ามี และจำนวน verified actions
3. ทำซ้ำโดยปฏิเสธรูปแบบที่สอง ตรวจว่ารูปแบบแรกยังอยู่ รูปแบบที่สองยังไม่ถูกใช้ และเป้าหมายรวมยังไม่สำเร็จ
4. ส่งคำสั่งแก้ข้อความไทยใน Editor จำลอง หลัง Objective verified กดคัดลอกข้อความที่ตรวจแล้ว วางใน Notepad เปล่า ตรวจทั้ง Unicode และบรรทัดว่าง เริ่มงานใหม่แล้วยกเลิก ตรวจว่าผลเก่าไม่สามารถคัดลอกในฐานะ verified output

## 3. ตัวถอดเสียงแบบ optional

Portable มาตรฐานไม่มี faster-whisper ตัวแอปใช้ Python ใน runtime ของตัวเอง การติดตั้งใน Python ของระบบไม่เพิ่มความสามารถให้ Portable

ใช้ checkout ของ commit เดียวกันบนเครื่องทดสอบที่มีเครื่องมือ build เปิด development build จาก repository ให้ Brain ใช้ .venv ตามคู่มือ Windows Setup ติดตั้ง faster-whisper เฉพาะหลังตรวจ dependency และได้รับอนุญาต โดยใช้ `.venv\Scripts\python.exe -m pip install faster-whisper` หรือ wheel ที่อนุมัติไว้สำหรับ Python 3.12 x64 เอง ตรวจ import ด้วย interpreter เดิม เลือกโมเดล CTranslate2 แบบ local ที่เตรียมไว้และมี model.bin กับ tokenizer.json แอปไม่ดาวน์โหลดโมเดล

เริ่มจาก WAV mono PCM16 ยาวไม่เกิน 20 วินาที ที่มีเสียงพูดทดสอบสองช่วงคั่นด้วยความเงียบ ถ้าได้สอง final ในเซสชันเดียว ให้บันทึกเวลาช่วงแรกและช่วงถัดไป พร้อม PID ของ child ที่ระบุได้แน่นอน ถอดเสียงอีกรอบแล้วหยุดระหว่างประมวลผล ตรวจว่าไม่มี transcript เก่ามาทีหลังและ child ออกจากระบบ วัด RSS ของ child ก่อนและหลังถอดเสียงและตรวจว่า PID หายไปเมื่อจบเซสชัน ถ้าขาดโมเดลหรือวัดไม่ได้ให้ระบุ BLOCKED หรือ Unknown

## 4. รายงานเวลา

| ค่า | วิธีอ่าน |
|---|---|
| Decision / Planner | เวลา wall-clock ต่อ request จาก Brain รวม network, provider และ stream |
| Ollama inference | Unknown ใน UI ปัจจุบัน ใช้ข้อมูลระยะเวลาการประมวลผลจาก Ollama ที่จับคู่กับคำขอเดียวกันได้ หากไม่มีให้เว้น |
| Apply / Verify | เวลาของการเปลี่ยนสถานะจำลองและตรวจผลใน reducer ตามลำดับ ไม่รวม UI หรือเวลารอ tick |
| Approval | เวลาที่ผ่านในช่วงรออนุมัติที่อนุมัติหรือหมดเวลา ไม่รวมช่วงที่จบด้วยการปฏิเสธ |
| Total | เวลางานในแอป รวมรอผู้ใช้ การหน่วง request และ scheduling |
| Application overhead | ยังไม่มีตัวเลขรวม ดู Apply/Verify แยก อย่านำเวลาที่เหลือทั้งหมดไปนับเป็น overhead |

แม้ตั้ง Ollama โมเดลเดียวกัน Decision เป็นคำขอแยกในรอบแรก Planner ถูกเรียกใหม่ตามแต่ละ observation จึงมีค่าใช้เวลาซ้ำบางส่วน ฝั่ง Local-only ควรทดลองย่อ context ของ Decision แยกจาก Planner กับ workload เดิมก่อนพิจารณาปรับ routing ห้ามข้าม Safety Gate หรือการอนุมัติ

## 5. ขอบเขตหลักฐาน

HEAD ของ PR #17 fb1d7fc, #18 3935cfe และ #19 dfefb3d มี Windows CI ผ่านก่อนเริ่มการแก้ชุดนี้ การรัน Ollama จริงใน Cloud และทดสอบเสียงจริงยังไม่ได้ทำ รายงาน A4 เดิมมีข้อผิดพลาดกว้าง ๆ หลังรับ planner metrics จึงยังสรุปสาเหตุไม่ได้ ชุดเทสต์ใช้ HTTP จำลองและเสียงจำลอง ไม่มี API แบบเสียเงิน

ส่งผลเป็น commit, Windows build, รุ่น Ollama, กรณีทดสอบ, ผล PASS/FAIL/BLOCKED, เวลาและข้อความ error โดยตัดข้อความดิบ คีย์และพาธส่วนตัวออก
