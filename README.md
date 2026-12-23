<p align="center">
  <img src="https://img.shields.io/badge/Minecraft-Java%2026.3-5D9C3F" alt="Minecraft Java 26.3">
  <img src="https://img.shields.io/badge/Rust-stable-B7410E?logo=rust&logoColor=white" alt="Rust">
  <a href="https://github.com/TimeAndTimeStudio/TML-Android"><img src="https://img.shields.io/badge/platform-Android-2A2470" alt="Android"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-3B2F7E" alt="GPL-3.0 license"></a>
</p>

<p align="center">
  <a href="#ดาวน์โหลด"><b>ดาวน์โหลด</b></a> ·
  <a href="#tml-คืออะไร"><b>TML คืออะไร</b></a> ·
  <a href="#ประสิทธิภาพ"><b>ประสิทธิภาพ</b></a> ·
  <a href="#สร้างจากซอร์ส"><b>สร้างจากซอร์ส</b></a>
</p>

# TML Android

**TML คือพอร์ตของ Minecraft: Java Edition 26.3 บน Android ที่เน้นความเบาและความลื่น** TML อ่านโลกแบบเดียวกับ Java Edition ใช้กฎเดียวกัน สร้างภูมิประเทศแบบเดียวกัน และรันบน Android โดยตรง — ไม่มี Java virtual machine และไม่มีการแปล OpenGL — จึงเปิดเกมได้เร็วและลื่นบนมือถือ

> ไม่ใช่ผลิตภัณฑ์ทางการของ Minecraft และไม่มีความเกี่ยวข้องหรือได้รับการรับรองจาก Mojang หรือ Microsoft TML ไม่มีโค้ด แอสเซ็ต หรือข้อมูลของ Minecraft อยู่ในตัว คุณต้องมีสำเนา Minecraft: Java Edition 26.3 ที่ได้มาอย่างถูกต้องด้วยตัวเอง

## ดาวน์โหลด

ดาวน์โหลด `tml-<version>-arm64-v8a.apk` ตัวล่าสุดจาก
[หน้า releases](https://github.com/TimeAndTimeStudio/TML-Android/releases) แล้วเปิดบนมือถือ
(Android จะถามว่าอนุญาตให้ติดตั้งแอปจากเบราว์เซอร์หรือตัวจัดการไฟล์หรือไม่)

**สิ่งที่ต้องมี** Android 8 ขึ้นไป ไดรเวอร์กราฟิกที่รองรับ และพื้นที่ว่างประมาณ 2 GB เข้าสู่ระบบด้วยบัญชี Microsoft ที่เป็นเจ้าของ Minecraft: Java Edition หรือเล่นแบบออฟไลน์ (เซิร์ฟเวอร์ส่วนใหญ่ต้องเข้าสู่ระบบ) ไม่ต้องใช้คอมพิวเตอร์: ครั้งแรกที่เปิด TML จะดาวน์โหลดไฟล์เกมจากเซิร์ฟเวอร์ของ Mojang และเตรียมไฟล์บนมือถือให้เองครั้งเดียว พร้อมแสดงความคืบหน้าในทุกขั้นตอน

## TML คืออะไร

- **ตัวเกม:** โหมดผู้เล่นคนเดียวที่มีการสร้างโลกแบบวานิลลา ม็อบ ชาวบ้าน การบุกหมู่บ้าน เรดสโตน ทุกคำสั่ง HUD และสมุดสูตรอาหาร ใช้เซฟในรูปแบบของวานิลลา โลกเวอร์ชัน 1.8 ถึง 26.2 จะถูกอัปเกรดแบบเดียวกับวานิลลา มัลติเพลเยอร์ LAN และเซิร์ฟเวอร์ทำงานเหมือนต้นฉบับ
- **ตั้งค่าบนมือถือ:** ไฟล์เกมจะถูกดาวน์โหลดและเตรียมบนมือถือด้วย Java runtime ที่ดึงมาเฉพาะงานนี้และลบออกเมื่อเสร็จ ขั้นตอนการเตรียมจะรายงานทุกขั้นตอนพร้อมจำนวนไฟล์ ไม่มีปุ่ม "import game files" และไม่ขอสิทธิ์เข้าถึงไฟล์ทั้งหมด — ไฟล์เกมอยู่ในพื้นที่เก็บข้อมูลส่วนตัวของแอป
- **ปุ่มควบคุมบนจอสัมผัส:** ปรับย้าย ปรับขนาด และปรับความโปร่งใสได้ มีทั้งจอยสติ๊ก D-pad หรือแตะแบบ Bedrock เพื่อโต้ตอบ ใช้ไจโรสโคม์เล็งเป็นค่าเริ่มต้นปิด และมีการสั่นเมื่อขุดบล็อก
- **Resource pack:** resource pack และ resource pack ของเซิร์ฟเวอร์โหลดได้ resource pack ของเซิร์ฟเวอร์จะ**ถามก่อน** (ค่าประกอบของวานิลลายังเป็นค่าเริ่มต้น — ไม่มีการยอมรับอัตโนมัติ)
- **TML UI pack ที่มาพร้อมแอป:** การติดตั้งใหม่จะได้ TML UI หนึ่งครั้ง ถ้าลบออกแล้วจะไม่กลับมาอีก
- **ไฟล์ของคุณ:** โลก resource pack และการตั้งค่าอยู่ในโฟลเดอร์ `TML` บนพื้นที่เก็บข้อมูลของมือถือ เปิดดูได้จากตัวจัดการไฟล์ใดก็ได้ ไฟล์เกมขนาดใหญ่ (`resources/`, `minecraft/`) อยู่ในพื้นที่เก็บข้อมูลของแอปและไม่ถูกคัดลอกไปยังพื้นที่ร่วม
- **การวินิจฉัย:** แสดง FPS หน่วยความจำ และอุณหภูมิแบบซ้อนทับ มีรายงานแครช และมี ZIP บันทึกข้อมูลวินิจฉัยให้ส่งออกได้ที่ **Options → Diagnostics**

## Shader pack

TML มี shader pack ติดมากับแอป 1 ตัว คือ **TML-Bliss-Light** (`TML-Bliss-Light.zip` ฝังอยู่ในตัวแอป) เปิดเป็นค่าเริ่มต้นและปิด/เปิดได้ที่ **Video Settings → Shaders** ส่วนค่าสี exposure และเงา ตั้งได้ที่หน้า Shader Settings

TML ไม่มีระบบติดตั้ง shader pack จากภายนอก: ไม่มีโฟลเดอร์ `shaderpacks/` ในโฟลเดอร์ผู้เล่น และ loader รับเฉพาะ pack ที่ฝังมากับแอปเท่านั้น pack ถูกเขียนไว้ในแคชภายในแอป จึงไม่มี Iris/OptiFine pack อื่นให้เพิ่มและไม่มีการแปล pack จากผู้ใช้

สิ่งที่ TML เก็บมาจากงานด้านการเรนเดอร์: GPU occlusion culling ของส่วนภูมิประเทศ (พร้อม depth test ใน shader บน Android), การเลือก indirect draw ที่วัดผลแยกตามอุปกรณ์, บัฟเฟอร์ HUD ที่ใช้ซ้ำได้, การข้าม pass OIT ที่ว่างเปล่า และตาราง ambient occlusion ขนาดหนึ่งไบต์ใน mesher

**Resolution Scale** (render scale) ปรับได้ที่ **Video Settings → Quality** เหมือนค่าคุณภาพอื่น ๆ — ไม่มีการลดคุณภาพภาพให้อัตโนมัติ

## ประสิทธิภาพ

เหตุผลหลักที่มี TML คือเวลาต่อเฟรม สิ่งที่ TML มีให้:

| ฟีเจอร์ | ที่ตั้งค่า |
| --- | --- |
| Occlusion culling ของส่วนภูมิประเทศที่ถูกบัง | เปิดเป็นค่าเริ่มต้น (`HORIZON_GPU_CULL=0` เพื่อปิด) |
| Indirect multi-draw เฉพาะที่วัดแล้วเร็วขึ้น | ทดสอบอัตโนมัติตามอุปกรณ์ เก็บหรือทิ้ง |
| บัฟเฟอร์ HUD vertex/patch/blend ใช้ซ้ำข้ามเฟรม | เปิดเสมอ |
| ข้าม pass OIT เมื่อเฟรมไม่มีอะไรต้องวาด | เปิดเสมอ |
| ตาราง AO ขนาดหนึ่งไบต์ใน mesher | เปิดเสมอ |
| ค่าเริ่มต้นตามอุปกรณ์ เลือกตอนเปิดครั้งแรก | Video Settings |

ตัวแปรสภาพแวดล้อม `HORIZON_*` ใน `TML/horizon-args.txt` ใช้แทนค่าข้างต้นได้ทุกตัวเพื่อการทดสอบ

## ที่มาของโปรเจกต์

TML Android นี้ fork มาจาก [ludovic111/horizon](https://github.com/ludovic111/horizon) (TML) ซึ่งพัฒนาต่อจาก Horizon Android ของ [Vasysik](https://github.com/Vasysik/horizon-android) และ TML ต้นฉบับของ [JuanLuci](https://github.com/JuanLuci) โดย [Ludovic Marie](https://lu4ovic.com) ([@ludovic111](https://github.com/ludovic111)) เป็นผู้สร้าง TML

## สร้างจากซอร์ส

ต้องมี: Rust (stable พร้อม target `aarch64-linux-android`), Android SDK (build-tools 35.0.0, platform 36, NDK r28c), JDK และ Python 3.10 ขึ้นไป

```sh
git clone https://github.com/TimeAndTimeStudio/TML-Android.git
cd TML-Android
python packaging/android/build_apk.py            # APK อยู่ที่ target/android/
```

การบิลด์คอมไพล์ exporter ด้วย JDK ของเครื่องและแพ็กเกจที่ตรวจสอบแล้ว ใช้ `HORIZON_MINECRAFT_DIR` เป็นแหล่งอ่านอย่างเดียวเมื่อตั้งค่าไว้ ถ้าไม่ตั้งจะดาวน์โหลดข้อมูลที่ล็อก checksum ไว้ไปยังแคชบิลด์ที่ git ไม่ติดตาม Minecraft jar, ไลบรารี และแอสเซ็ต **ไม่เคย** ถูกแพ็กเกจใน APK — บนมือถือ เกมจะดึงจาก Mojang และเตรียมเองที่นั่น

ทุกครั้งที่ push จะมีการบิลด์ APK ใน GitHub Actions (`android.yml`) และ runs ที่สำเร็จบน `main` จะถูกเผยแพร่เป็น release

## โครงสร้างโปรเจกต์

- `crates/` — workspace: `horizon-client` (เกมเพลย์), `horizon-client-render` (การเรนเดอร์, HUD, หน้าจอ), `horizon-world` (ข้อมูลโลก, worldgen), `horizon-protocol`, `horizon-prepare` (ขั้นตอนการเตรียมบนมือถือ) และอื่น ๆ
- `packaging/android/` — `build_apk.py`, การลงนาม และไฟล์สำหรับ release
- `third_party/` — ไลบรารีของบุคคลที่สามที่เก็บไว้ในโปรเจกต์

## สัญญาอนุญาต

repo นี้และแอป TML Android แจกจ่ายภายใต้ [GNU General Public License v3.0](LICENSE) ทั้งหมดเท่าที่กฎหมายอนุญาต: โค้ดที่ fork นี้เพิ่มหรือแก้ใหม่เป็น GPL-3.0 และลิขสิทธิ์เป็นของ TimeAndTimeStudio

โค้ดเดิมจาก TML/Horizon ยังคงอยู่ภายใต้ [MIT License](LICENSE-MIT) และต้องคงประกาศลิขสิทธิ์ของ Ludovic Marie และผู้ร่วมพัฒนา Horizon ไว้ตามเงื่อนไข MIT (ดูรายละเอียดใน [Third-party notices](THIRD_PARTY_NOTICES.md)) ไลบรารีใน `third_party/` ใช้สัญญาอนุญาตของตัวเอง

Minecraft เป็นเครื่องหมายการค้าของ Mojang Synergies AB โค้ดและแอสเซ็ตของ Minecraft เป็นของ Mojang และ Microsoft และอยู่ภายใต้ [Minecraft EULA](https://www.minecraft.net/en-us/eula) ไฟล์ที่เตรียมไว้จะอยู่ในอุปกรณ์ของคุณเท่านั้นและไม่ถูกเผยแพร่

เครดิตและสัญญาอนุญาตของบุคคลที่สาม: [Third-party notices](THIRD_PARTY_NOTICES.md)

## ผู้ร่วมพัฒนา

ผู้ร่วมพัฒนาของ repo นี้: **TimeAndTimeStudio**

ต้นฉบับของโค้ดมาจาก TML โดย [JuanLuci](https://github.com/JuanLuci), Horizon Android โดย [Vasysik](https://github.com/Vasysik) และ TML โดย [Ludovic Marie](https://lu4ovic.com) ([@ludovic111](https://github.com/ludovic111)); ประกาศลิขสิทธิ์ของต้นฉบับอยู่ใน `LICENSE-MIT` และ `THIRD_PARTY_NOTICES.md`
