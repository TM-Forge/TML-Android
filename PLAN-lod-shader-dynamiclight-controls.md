# แผนงาน: LOD, ปรับปรุง shader (ใบไม้หนาแบบ vanilla), Dynamic light เปิดเป็นค่าเริ่มต้น และถอดระบบ JoyControl

> **สถานะ:** ลงโค้ดครบทั้ง 5 งานแล้วใน `work/TML-Android` (commit ภายในเครื่อง ยังไม่ push/deploy) — ข้อที่ต้องวัดบนเครื่องจริง (FPS/1% low/ภาพเทียบ) ยังไม่ได้วัด ดู §9
> **ที่เก็บโค้ด:** `work/TML-Android` (fork ของ TML / Horizon — Minecraft Java 26.3 บน Rust)
> **อ้างอิงที่ศึกษา:** <https://github.com/starling-client/starling> และ release `v0.9.3` (17 ธ.ค. 2026)
> **หลักการ:** ไม่มีงานไหนแตะ `work/Mod` (ฝั่งเซิร์ฟเวอร์) และไม่มีงานไหน deploy อะไรเองโดยไม่สั่ง

---

## 0. สรุปสั้น — 5 งาน

| ลำดับ | งาน | ขนาด | ผลที่ผู้เล่นเห็น |
|---|---|---|---|
| 1 | Dynamic light เปิดเป็นค่าเริ่มต้น | เล็กมาก | คบไฟ/ไฟฉายในมือเรืองแสงรอบตัวทันทีที่ติดตั้ง |
| 2 | แก้ใบไม้ให้หนาแบบ vanilla (shader ของ TML เอง) | กลาง | ใบไม้กลับมาทึบเท่า vanilla ทั้งใกล้และไกล |
| 3 | **ปรับ shader TML ให้ลื่นที่สุด** | ใหญ่ (วัดมากกว่าแก้) | FPS สูงขึ้น/เฟรมนิ่งขึ้นทุกเครื่อง โดยไม่เปลี่ยนหน้าตา |
| 4 | LOD: เปิดให้เต็มที่ + พอร์ตของที่ starling มี | ใหญ่ | ระยะมองไกลขึ้นโดย FPS ไม่ตก |
| 5 | ถอดระบบ JoyControl (GoyControl) ออก | ใหญ่ (ค้นโค้ดเยอะ) | เมนูตั้งค่าปุ่มสั้นลง เหลือ MCPE เดียว |

ลำดับที่แนะนำให้ทำจริงคือ **1 → 2 → 3 → 4 → 5** (งานเล็กก่อนให้เห็นผลเร็ว)
งาน 3 กับ 4 สลับกันได้ เพราะทั้งคู่พึ่งผลวัดเดียวกัน — ทุกงานแยกกันทดสอบได้อิสระ

---

## 1. สิ่งที่ศึกษาจาก starling

### 1.1 ความสัมพันธ์ของ repos

| | `TML-Android` (เรา) | `starling-client/starling` |
|---|---|---|
| คือ | fork ของ TML (Horizon) | fork เดียวกัน ชื่อเดิม "Horizon Android" |
| ดาว | — | 1,797 |
| ประวัติในเครื่อง | 247 commits | checkout แบบ shallow 1 commit (5 ธ.ค. 2026) |
| crates | จำนวนหนึ่ง | **มากกว่าเรา 58 crates** (เราไม่มี crate ไหนที่ starling ไม่มี) |

> **ข้อจำกัดสำคัญ:** checkout ของ starling ในเครื่องเก่ากว่า release `v0.9.3`
> จึงเทียบโค้ดได้เฉพาะของที่ยังอยู่ใน snapsho 5 ธ.ค. ก่อนพอร์ตงานไหน
> ให้ `git fetch --tags` แท็ก `v0.9.3` ขึ้นมาก่อนเสมอ

### 1.2 starling `v0.9.3` มีอะไรที่ควรเอาตาม

เรียงตามความเกี่ยวข้องกับ 4 งานหลัก (**ต้องตรวจก่อนว่าเรามีแล้วหรือยัง** — ยังไม่ได้ตรวจทุกข้อ):

| หัวข้อใน release | รายละเอียด | เกี่ยวกับงานไหน | ทำอย่างไร |
|---|---|---|---|
| Graphics: Adreno 600–730 | shader pack คอมไพล์ทีละโปรแกรม (กัน driver crash ตอนโหลด pack) | งาน 2, งาน 3 | ตรวจ `horizon-shaders` ว่าคอมไพล์ทีเดียวหรือทีละโปรแกรม |
| Graphics: pack หนักเกินไป | driver ตาย → ปิด pack นั้น แทนที่จะปิดเกม | งาน 2, งาน 3 | ตรวจ catch path ตอนโหลด shader pack |
| Graphics: PowerVR | วิธี animate เท็กซ์เจอร์อีกแบบ (กันจอดำ) | งาน 2 | ตรวจว่าเราเจอไหม (เราใช้ Vulkan เป็นหลัก) |
| Graphics: Vulkan ใน launcher | เลือก Vulkan แล้วได้ Vulkan จริง | งาน 3 | ตรวจ launcher |
| Controls: จอย/เรือ | เรือวิ่งตรง ไม่เบี้ยวจากคันโยก และ server ดึงกลับ → ถามว่าจะขับคันโยกยังไง | งาน 5 (เหลือ MCPE) | บันทึกไว้ ใช้ได้เฉพาะโหมดจอยที่เหลือ |
| Controls: layout นำเข้า | Zalith Launcher 2 / MojoLauncher / PojavLauncher เก็บสี จอย ป้าย ตำแหน่งได้ 64 ปุ่ม | งาน 5 | ตรวจว่าต้องรองรับไหมหลังถอด GoyControl |
| Controls: Use/Attack on Toggle | แตะครั้งเดียวไม่วางบล็อกรัว ๆ | งาน 5 | ตรวจ path ของ toggle |
| Controls: เมาส์ปุ่มขวา | บางเครื่องส่งเป็นปุ่ม Back → ใช้ได้ | งาน 5 | ตรวจ key mapping |
| Controls: F2 | คีย์บอร์ดจอสัมผัส กด F2 ถ่ายจอ (เปิดแชทด้วย) | งาน 5 | เพิ่มเล็ก ๆ ได้ |
| New: เตรียมเกมต่อในพื้นหลัง | ออกจากแอประหว่างเตรียมไฟล์เกมได้ | เสริม | ตรวจว่าเรามีไหม |
| New: native mods อัปเดตเอง | อัปเดตจาก catalog | เสริม | **ยังไม่มี catalog** → ข้าม เว้นแต่เราจะเอา `starling-catalog` มาด้วย |
| Fix: Ely.by skins | เซิร์ฟยุ่ง ๆ แล้วหมด thread → app ค้าง | เสริม | ตรวจ |
| Fix: resource pack ชื่อไฟล์ผิด | ไม่บล็อกตอนเปิดเกม | เสริม | ตรวจ |
| Fix: เรือ (พาย เสียง เข้าโลกนั่งเรือ) | หลายจุด | เสริม | ตรวจ |
| Fix: mods ที่มี bridge ของตัวเอง (Sunrise Tweaks) | คอมไพล์ผ่าน | เสริม | ตรวจ (เกี่ยวกับ `horizon-mod-*` ที่เราไม่มี) |

### 1.3 สิ่งที่ starling มีในโค้ดแล้วเราไม่มี (ตรวจแล้ว ตรงนี้คือของจริง)

| สิ่งที่มี | ไฟล์ฝั่ง starling | เรา |
|---|---|---|
| `ZoomAim` — ซูมแล้วขอ far tile ละเอียดขึ้น | `lod.rs` (`ZoomAim::new`, `MAX_ZOOM_BOOST`, `ZOOM_YAW_STEP`) | **ไม่มี** |
| extra `lodZoomDetail` (คีย์ `lodZoomDetail` ใน `horizon-extras.txt`) | `extras.rs:226`, default ที่ `extras.rs:150` | **ไม่มี** |
| `DETAIL_BUDGET` 3 มิลลิวินาทีต่อเฟรม — จำกัดงาน detail ต่อเฟรม กันเฟรมสะดุด | `lod.rs:229`, ใช้ที่ `lod.rs:2749` | **ไม่มี** |
| `RETURN` / `RETURN_BACKLOG` / `RETURN_FINE_LEVEL` / `RETURN_SEAM_WAIT` — ดึง tile กลับเป็นละเอียดเมื่อเลื่อนกลับ/ซูมออก | `lod.rs:214-…` | **ไม่มี** |
| `Summary` enum + `take_summary` / `apply_summary` / `replan` / `over_covered` / `seam_open` / `bring_back` | `lod.rs` | **ไม่มี** (เราใช้ชื่ออื่น/ยังไม่มี) |
| `HELD_SAMPLE_STEP` = 500 มิลลิวินาที | `lod.rs:81` | เรามี = **250** มิลลิวินาที (`lod.rs:59`) |
| `QUEUED_PER_SAMPLER` = 32 | `lod.rs` | ต้องเทียบ |
| crates ที่เราไม่มี (58 ตัว) | `horizon-shader-api`, `horizon-polytone`, `horizon-optifine`, `horizon-hdr`, `horizon-perf*`, `horizon-dualsense`, `horizon-narrator`, `horizon-anticheat`, `horizon-mod-*`, `starling-catalog` … | ไม่มี — เลือกเอาเฉพาะที่เข้ากับเรา |

> **ข้อสังเกต:** ฝั่งเรามีของที่ starling snapsho นี้ไม่มีเหมือนกัน เช่น
> `suggest_reduced_far_detail` / `lod_capped` / `lod_distance_capped` (`graphics.rs:499,540,547`)
> ที่ปรับ LOD ตาม GPU — แปลว่าสองฝั้งเดินคนละทางมาระยะหนึ่งแล้ว ห้าม copy ทั้งไฟล์ ให้ port เป็นจุด ๆ

---

## 2. งานที่ 1 — Dynamic light เปิดเป็นค่าเริ่มต้น

### สถานะปัจจุบัน (ตรวจแล้ว)

| เรื่อง | ตำแหน่ง | ค่าตอนนี้ |
|---|---|---|
| ค่าเริ่มต้น | `horizon-client-render/src/extras.rs:157` | `dynamic_lights: false` |
| ไฟล์ตั้งค่า | `horizon-extras.txt` ข้าง `options.txt` (`extras.rs:8`) | เขียนครบ **ทุกคีย์** ทุกครั้ง |
| คีย์ในไฟล์ | `dynamicLights` (`extras.rs:227`) | — |
| ตัวเปิด/ปิดใน UI | `Item::DynamicLights` → `horizon.extras.dynamic_lights` (`extras.rs:533,557,590`) | ต้นทุนประเมิน `Cost::Low` (`extras.rs:690`) |
| จุดที่อ่านค่า | `horizon-client/src/game/dynamic_lights.rs:19` (`if !self.settings.extras.dynamic_lights` → คืนว่าง) | ปิด = shader ข้าม loop เลย |
| ขอบเขตแสง | `dynamic_light.rs` `MAX = 16` แหล่งใกล้กล้องที่สุด | client-only ตอน render เท่านั้น ไม่แตะ light engine / mesh / เซฟ |

### แผน

1. **เปลี่ยน default เป็น `true`** ที่ `extras.rs:157`
2. **ทำ migration ครั้งเดียว** — เพราะ `Extras::parse` เริ่มจาก `default()` แล้วทับด้วยค่าในไฟล์
   ผู้เล่นเก่าที่เคยเปิดเกมแล้วจะมี `dynamicLights:false` ค้างอยู่ในไฟล์ **แปลง default อย่างเดียวไม่พอ**
   - เพิ่มคีย์ `version` ใน `horizon-extras.txt` (ตอนนี้ยังไม่มี — ตรวจแล้ว)
   - บรรทัดแรกที่เจอ `version` ต่ำกว่าที่กำหนด → สวิตช์ `dynamicLights` เป็น `true` หนึ่งครั้ง แล้วเขียน `version` ใหม่
   - ผู้เล่นที่**ปิดเองภายหลัง** หลัง migration แล้ว จะไม่ถูกเปิดซ้ำ (เพราะ version สูงแล้ว)
3. **วัดต้นทุนจริง** ก่อนปิดงาน: เครื่อง mid-range/low-end, เข้าป่าทึบ, ถือคบไฟ
   - จับ FPS เฉลี่ย/1% low ด้วยตัวนับที่มีอยู่แล้ว (`fps`, `fps_lows` extras)
   - ถ้าต้นทุนเกินที่รับได้ → ลด `MAX` ฝั่ง shader หรือจำกัดแหล่งแสงตามระยะ แทนที่จะปิดเป็นค่าเริ่มต้น
4. **ตรวจ UI**: ป้าย/คำอธิบายในหน้า extras ต้องบอกว่าเปิดเป็นค่าเริ่มต้นแล้ว
5. **เอกสาร**: อัปส่วนที่อธิบาย extras (`README.md` / `ROADMAP.md` / ไฟล์โน้ตที่มี) ให้ตรงว่าตอนนี้เปิดเป็นค่าเริ่มต้น

### เกณฑ์ผ่าน

- ติดตั้งใหม่ → คบไฟในมือเรืองแสงรอบตัวโดยไม่ต้องเข้าเมนูตั้งค่า
- ผู้เล่นเก่า (มี `horizon-extras.txt` แล้ว) → ได้เปิดแสงเช่นกันหลังเปิดเกมครั้งแรกหลังอัปเดต
- ผู้เล่นที่ปิดเอง → ยังปิดอยู่ ไม่ถูกเปิดซ้ำ
- FPS ที่เครื่องต่ำสุดที่ทดสอบ ตกไม่เกินเก็บไว้ในตารางเปรียบเทียบ

---

## 3. งานที่ 2 — ปรับ shader **ของ TML เอง**: ใบไม้หนาแบบ vanilla

### อาการที่พบ

เปิดตัวเลือก/ shader แล้ว **ใบไม้ดูบาง** (โปร่งกว่า vanilla) เป้าหมายคือให้กลับมา **หนา/ทึบเท่า vanilla fancy**

### ที่ต้องดูเป็นอันดับแรก: shader ของ TML เอง ไม่ใช่ pack ภายนอก

งานนี้อยู่ที่ **`crates/horizon-shaders` (~11,900 บรรทัด)** เป็นหลัก เพราะนั่นคือ shader ที่ผู้เล่นใช้อยู่ทุกวัน:

| ส่วน | ไฟล์ | เกี่ยวกับใบไม้อย่างไร |
|---|---|---|
| shader สำเร็จรูป (path หลัก) | `core_shader.rs` | ตัด alpha ที่ `color.a < 0.1` (`core_shader.rs:571,599`) — **เท่า vanilla** ต้องไม่ถูกยกเลิกโดยทางอื่น |
| ตัวแปลง shader pack (GLSL → WGSL ผ่าน naga) | `translate/mod.rs` | ใช้ `alphaTest`/`alphaTestRef` ของ pack (`translate/mod.rs:830-832`, `custom.rs:89`) — ถ้า pack กำหนดค่าสูงกว่า 0.1 ใบไม้จะบาง |
| หน้าตา/พาส | `post.rs`, `post/`, `pack.rs`, `textures.rs` | การเรียงเลเยอร์, การ blend, การ sample เท็กซ์เจอร์ (mip) |
| จุดที่ใช้จริงในเฟรม | `horizon-client-render/src/gfx.rs` (พาส `surface_pass`, `world_pass_after_culling`) | ใบไม้อยู่ในเลเยอร์ cutout ของพาสโลก |

> หมายเหตุ: ในเครื่อง **ไม่มีโฟลเดอร์ `packaging/shaderpacks`** (starling มี) —
> แปลว่าตอนนี้เราไม่ได้แถม pack ภายนอก อาการ "ใบไม้บาง" จึงน่าจะมาจาก path ของเราเองเป็นอันดับแรก

### จุดที่เป็นไปได้ทั้งหมด (ตรวจทีละข้อ อย่าเดา)

| # | สมมติฐาน | หลักฐานในโค้ด | ตรวจอย่างไร |
|---|---|---|---|
| 1 | preset ที่ใช้อยู่ปิด cutout ใบไม้ | `apply_preset` (`graphics.rs:1030-1047`) → `Preset::Performance` ตั้ง `cutout_leaves = false` ตัวอื่น `true` | ดู preset ปัจจุบันของผู้ทดสอบ แล้วเทียบ Performance กับ Balanced |
| 2 | `leaf_culling` ไม่ใช่ `Off` | `graphics.rs:380-400` — `Off` = "Every leaf face, as vanilla's fancy leaves draw them" (ค่าเริ่มต้น `streaming.rs:1067`) | ตั้ง `Off` แล้วเทียบ; ตรวจว่า preset/LOD ตั้งค่าอื่นแทนหรือไม่ |
| 3 | shader pack ใช้ alpha test สูงกว่า vanilla | built-in ตัดที่ `a < 0.1` เท่า vanilla (`core_shader.rs:571`); แต่ path ของ pack ใช้ค่าจาก pack (`translate/mod.rs:830-832`, `alphaTestRef` ที่ `custom.rs:89`) | เทียบ `alphaTestRef` ของ pack กับ 0.1 |
| 3ก | **พาส cutout ของ TML เองถูกแทนที่/ข้าม** เช่น ใบไม้หลุดไปอยู่ในพาส translucency ที่ blend แล้วเห็นทะลุ | `improved_transparency` (`settings.rs`), การจัดเลเยอร์ใน `gfx.rs` | ถ่ายภาพหน้าเดียวกันสลับ `improved_transparency` แล้วเทียบ |
| 4 | mipmaps กัด alpha ใบไม้ตอนไกล | `mipmap_levels` จาก preset (`graphics.rs:1045`) — ยิ่งเยอะยิ่งเห็นใบหายไกล | ปิด mipmaps แล้วดูใบไม้ไกลว่ากลับมาไหม |
| 5 | LOD ไกลทำใบไม้หยาบ | `lod/mesh.rs`, `vanillagen/lod.rs`, `FarDetail::coarseness` (`graphics.rs:298`, ค่าเริ่มต้น `Full` ที่ `graphics.rs:700`) | ปิด/เปิด LOD เทียบกันที่ระยะเดียวกัน |
| 6 | ใบไม้ถูกวาดผ่านพาส translucency | `improved_transparency` (`settings.rs`) | ปิด/เปิดเทียบ |

### แผน

1. **ถ่ายภาพเทียบก่อนแก้** (baseline): vanilla เทียบกับเรา ที่เมล็ดเดียวกัน ระยะเดียวกัน
   4 ชุด = {ใกล้, ไกล} × {preset Performance, preset Quality} พร้อมบันทึกค่า `cutout_leaves`, `leaf_culling`, `mipmap_levels`, `far_detail`
2. **แก้ตามจุดที่พิสูจน์ว่าเป็นสาเหตุ** เท่านั้น — เป้าหมายคือค่าที่ตรง vanilla fancy:
   - `leaf_culling = Off`, `cutout_leaves = true`
   - alpha test เท่า vanilla (`0.1`) ทั้ง built-in และ path ของ pack
   - mipmaps ไม่กัดใบไม้ (ตรวจ sampling ของเลเยอร์ cutout)
   - ใบไม้ระยะไกลยังเห็นเป็นพุ่ม (ไม่เหลือแต่ก้าน)
3. **ปรับ shader ข้ออื่นจาก starling ที่เข้าข่าย** (ตาราง 1.2 ฝั่ง Graphics) — ตรวจทีละข้อว่าเรามีแล้วหรือยัง ถ้าไม่มีค่อยพอร์ต
4. **ขึ้นเลข `?v=`/แคชฝั่งแพ็ก** ถ้าแตะ shader ของที่โหลดแบบมีแคช (คนละระบบกับเว็บไซต์ — ที่นี่คือ resource pack / shader cache)

### เกณฑ์ผ่าน

- ภาพใบไม้ใกล้/ไกลเทียบ vanilla แล้วไม่บางกว่า (เทียบ side-by-side 4 ชุดตามข้อ 1)
- `leaf_culling`, `cutout_leaves`, alpha test อยู่ในค่าที่ตารางสมมติฐานข้างต้นระบุว่าถูกต้อง (เท่า vanilla)
- FPS ไม่ตกจาก baseline เกินที่ตกลงไว้

---

## 4. งานที่ 3 — ปรับ shader ของ TML ให้ "ลื่นที่สุด"

### นิยาม "ลื่นที่สุด" (ตกลงกันก่อนวัด)

1. FPS เฉลี่ยสูงสุดที่เครื่องเป้าหมาย
2. **1 % low สูงสุด** (เฟรมที่แย่ที่สุด 1 % ต้องไม่ตก) — ผู้เล่นรู้สึกว่า "ลื่น" ตรงนี้ ไม่ใช่ค่าเฉลี่ย
3. ค่าเบี่ยงเบนของ frame time ต่ำ (ไม่มีเฟรมสะดุดเป็นระยะ)
4. **หน้าตาไม่เปลี่ยน** — งานนี้คนละงานกับงาน 2 (ใบไม้) ห้ามปนกัน

### หลักการ: วัดก่อนแก้ ห้ามเขียน shader ใหม่ทั้งก้อน

เครื่องมือวัด **มีอยู่แล้วในโค้ด** ไม่ต้องสร้างใหม่:

| เครื่องมือ | ใช้ทำอะไร |
|---|---|
| F3 overlay บรรทัด `TML GPU` / `own_pass_times`, สั่ง `gpu-passes on` | เวลาต่อพาส (ms) รายเฟรม |
| `horizon-ctl section-draws flat\|indirect\|direct`, `HORIZON_FLAT_DRAWS=1`, `HORIZON_GPU_CULL=0` ใน `horizon-args.txt` | A/B วิธีวาด section ด้วยมือ |
| `horizon-world/examples/lod_grid_bench.rs` | benchmark ฝั่ง LOD/เมช |
| ตารางเปรียบเทียบใน `FPS_PLAN.md` | baseline เดิม — **อ่านก่อน ห้ามวัดซ้ำโดยไม่ดูของเดิม** |

**หลักฐานจาก `FPS_PLAN.md` ที่มีอยู่แล้ว (ห้ามทำซ้ำของที่ตอบแล้ว):**

- ตัวเลขพาสเดิม: `World` 19.07 จากทั้งเฟม GPU 24.66 มส. (Flatten 1.73, Hand 1.24, Screen effects 1.10, Post 0.88, HUD 0.49)
- ลดความละเอียดเหลือ 50 % → พิกเซลหายไป 3 ใน 4 แต่ `World` ยังกิน 2 ใน 3 → **ที่เหลือเป็นต่อ-section ไม่ใช่ต่อพิกเซล**
- ทดลอง flat / indirect multi-draw + occlusion → **แพ้ทุกการเปรียบเทียบที่ซื่อสัตย์** บน Mali/Adreno ที่ทดสอบ → ปิดประเด็นนั้นแล้ว
- ข้อห้ามชัดเจนของแผนเดิม: *"Shader-pack, worldgen and mesher rewrites … a blind rewrite risks a worse regression"* → **ห้ามเขียน shader ใหม่ทั้งก้อน**

### แผนงาน เรียงตาม "ผลมาก → เสี่ยงน้อย"

**ขั้น A — วัด baseline ใหม่ (ครึ่งวัน)**
- เครื่องเป้าหมาย ≥ 2 สเปก (mid/low), สถานการณ์ 3 แบบ: ยืนนิ่งในป่า, บินเร็ว, เข้าโลกใหม่
- บันทึกตาราง ms/เฟรมต่อพาส + FPS เฉลี่ย + 1 % low + ค่าเบี่ยงเบน → ตารางอ้างอิงของงานนี้

**ขั้น B — เก็บงานค้างจาก `FPS_PLAN.md` ที่ยังไม่ได้ทำ (มีหลักฐานแล้วว่าควรทำ)**
1. `EntityCullingMode` ตอนนี้ค่าเริ่มต้น `Off` (`graphics.rs`) — เปิดสำหรับ preset มือถือแล้ววัดผลต่อจำนวน draw (เดิมค้างที่ P2.7)
2. `flatten` prepare สร้าง instance data ใหม่ทุกเฟรม (`gfx.rs:7599`) — เก็บไว้ถ้า section ไม่เปลี่ยน (เดิมค้างที่ P2.8)

**ขั้น C — ลดจำนวนพิกเซล (ทางที่หลักฐานชี้ว่าได้ผลที่สุด)**
3. ตรวจค่าเริ่มต้นของ `Upscaling` (`graphics.rs:445` — Native/Quality/Balanced/Performance/UltraPerformance) ว่าผู้เล่นทั่วไปได้ไหม แล้วเทียบผลกับภาพที่ยอมรับได้
4. `FrameGeneration::Fsr31` มีใน enum แล้ว (`graphics.rs:348`) แต่ `ALL` ยังมีแค่ `Off` (`graphics.rs:356`) — ตัดสินใจเปิด/ไม่เปิด **ด้วยผลวัด** (1 % low เทียบกับอาการ input lag)
5. TAA/อัปสเกล (`graphics.rs:443`) — ตรวจว่าต้นทุนคุ้มกับภาพไหม

**ขั้น D — ลดงานต่อ fragment (ตรงนี้คือส่วนที่แตะ shader จริง)**
6. ลำดับ alpha-test ก่อน lighting และบังคับ early-Z ในพาส cutout — ใบไม้/พุ่มเป็นแหล่ง overdraw ใหญ่สุด (เชื่อมกับงาน 2)
7. ตัด branch/loop ที่ไม่จำเป็นใน WGSL — โดยเฉพาะ **หลังงาน 1 ที่ dynamic light จะเปิดเป็นค่าเริ่มต้น**: ต้องวน `MAX = 16` แหล่งต่อ vertex (`dynamic_light.rs`) → วัดผลข้อนี้ร่วมกับขั้น A ด้วย มิฉะนั้นงาน 1 จะกิน FPS ที่ขั้น C หามาได้
8. ตรวจ `post.rs`/พาส screen effects ว่าปิดได้ไหมเมื่อไม่จำเป็น (ตัวเลขเดิม Post 0.88 + Screen effects 1.10 มส.)

**ขั้น E — ลดต่อ section / draw / state**
9. เลือกจำนวน section ต่อ draw call ตาม GPU (มี `lod_capped`/`lod_distance_capped` เป็นตัวอย่างแนวทางอยู่แล้ว)
10. shader variant/macro ที่ไม่ถูกใช้ → ตัดออก ให้คอมไพล์สั้นลง (เชื่อมกับข้อ Adreno ของ starling: คอมไพล์ทีละโปรแกรม)
11. `PresentMode` (`graphics.rs:161` Auto/Fifo/Mailbox/Immediate) และ `Pacing` (`graphics.rs:275` Efficient/Precise) — ตั้งค่าให้เหมาะแต่ละเครื่อง แล้ววัด 1 % low

**ขั้น F — ปิดงาน**
- รันตารางขั้น A ซ้ำทุกเครื่อง เทียบก่อน/หลัง + ถ่ายภาพยืนยันว่าหน้าตาไม่เปลี่ยน
- commit แยกทีละรายการ พร้อมตารางผลเขียนไว้ในเอกสารเดียวกันนี้

### เกณฑ์ผ่าน

- ทุกแถวของตาราง ms/เฟรม **ดีกว่าหรือเท่า baseline ไม่มีแถวแย่ลง** (เกณฑ์เดิมของ `FPS_PLAN.md`)
- 1 % low ดีขึ้นทุกเครื่องเป้าหมาย และค่าเบี่ยงเบน frame time ไม่สูงขึ้น
- ภาพเทียบก่อน/หลังเหมือนกัน (ยกเว้นรายการที่ตั้งใจเปลี่ยนค่าอัปสเกล ซึ่งต้องระบุต่างหาก)
- ไม่มีการ rewrite shader ทั้งก้อน — ทุกการแก้เป็นจุดเล็กพร้อมตัวเลขกำกับ

---

## 5. งานที่ 4 — LOD: เปิดให้เต็มที่ + พอร์ตของ starling

### สถานะปัจจุบัน (ตรวจแล้ว — LOD **มีอยู่แล้ว** ไม่ใช่ของใหม่)

| ส่วน | ไฟล์ | หมายเหตุ |
|---|---|---|
| ระบบหลัก | `horizon-client-render/src/lod.rs` (~6,084 บรรทัด) | terrain ระยะไกลนอกรอบ chunk ที่โหลด |
| เมช/แคช | `lod/mesh.rs`, `lod/cache.rs`, `gfx/lod.rs` | `cache.rs` เท่ากันทุกตัวอักษรกับ starling |
| สร้างแบบ vanilla (vanillagen) | `horizon-client/src/vanillagen/lod.rs` | |
| ฝั่งเน็ตเวิร์ก | `horizon-client/src/lod_net.rs` + `lod_net/` | มีทั้งสองฝั่ง |
| ตัวเลือก | `FarDetail { Full, Reduced, Mobile }` (`graphics.rs:298`) | ค่าเริ่มต้น `Full` (`graphics.rs:700`) |
| UI | `graphics_ui.rs:59,563,712-714` — "Far Detail" | มีปุ่มเลือกแล้ว |
| ปรับตาม GPU | `suggest_reduced_far_detail`, `lod_capped`, `lod_distance_capped` (`graphics.rs:499,540,547`) | เรา starling ไม่มี |
| benchmark | `horizon-world/examples/lod_grid_bench.rs` | ใช้เป็น baseline ได้เลย |

### แผน

**ขั้น A — วัดของเดิมก่อน (1 วัน)**
- baseline FPS / RAM / VRAM ที่ RD 16, 24, 32 ทั้ง `FarDetail` สามค่า ด้วย `lod_grid_bench` + ทดสอบในเครื่องจริง
- บันทึกเป็นตารางอ้างอิงก่อนแก้อะไรทั้งสิ้น

**ขั้น B — พอร์ตของ starling ที่มีหลักฐานว่าดีกว่า (ทำทีละจุด แยก commit)**
1. `DETAIL_BUDGET` (3 มส./เฟรม) — จำกัดงาน detail ต่อเฟรม แก้อาการเฟรมสะดุดตอน far tile อัปเดต
2. `RETURN_*` + `bring_back` — ดึง tile กลับเป็นละเอียดเมื่อเลื่อนกลับ/ซูมออก (กันภาพเบลอค้าง)
3. `Summary` enum + `replan` / `over_covered` / `seam_open` — จัดการขอบต่อเนื่องระหว่าง tile
4. `ZoomAim` + extra `lodZoomDetail` — ซูมแล้วขอ far tile ละเอียดขึ้นอัตโนมัติ (ผูกกับ zoom ที่เรามีแล้ว)
5. เทียบ `HELD_SAMPLE_STEP` (เรา 250 มส. / starling 500 มส.) และ `QUEUED_PER_SAMPLER` — เลือกค่าจากผล benchmark **ห้าม copy ค่ามั่ว**
6. `sampling_threads` / `meshing_threads` — เทียบสูตรสองฝั่งว่าต่างกันไหม แล้วเลือกค่าที่ดีกว่าจากเครื่องจริง

**ขั้น C — ทำให้ผู้เล่นได้ประโยชน์จริง**
- ตรวจค่าเริ่มต้น `far_detail` และพฤติกรรม `suggest_reduced_far_detail` ว่าผู้เล่นทั่วไปได้ระยะไกลไหม
- เพิ่ม/ปรับป้ายใน UI ให้เข้าใจว่า "Far Detail" ส่งผลอย่างไร (ยิ่งต่ำ ยิ่งไกล แต่หยาบ)
- ตรวจว่า LOD เปิดค่าเริ่มต้นไหมใน preset แต่ละตัว

**ขั้น D — ทดสอบและปิดงาน**
- `cargo test` ทั้ง workspace + `lod_grid_bench` ก่อน/หลัง
- ทดสอบในเครื่องจริง ≥ 2 สเปก (mid/low) — เลื่อนไปมาแถวขอบโหลด chunk ดูไม่มีภาพกระตุก/ขอบแตก
- บันทึกผลเทียบ baseline ของขั้น A

### เกณฑ์ผ่าน

- ผล benchmark ดีกว่าหรือเท่า baseline ทุกแถว ไม่มีแถวแย่ลง
- ขอบต่อเนื่องไม่แตก ไม่มี tile ค้างเบลอเมื่อเลื่อนกลับ
- ผู้เล่นตั้ง Far Detail ได้เข้าใจจากป้ายใน UI

---

## 6. งานที่ 5 — ถอดระบบ JoyControl (ชื่อในโค้ด: **GoyControl**) ออก

### รอยเท้าที่ตรวจแล้ว

**185 บรรทัด ใน 7 ไฟล์**

| ไฟล์ | อะไรบ้าง |
|---|---|
| `horizon-client-render/src/android_controls/layout.rs` | `enum ControlStyle { Mcpe, GoyControl }` (ค่าเริ่มต้น `Mcpe`), `default_for_style`, `list_presets` |
| `horizon-client-render/src/android_controls.rs` | ตัดสินสไตล์ที่ `:451,472,616,630,930,947`, และ **บังคับเปลี่ยนสไตล์ที่ `:2020`** |
| `horizon-client-render/src/android_controls/custom.rs` | `use_goy_style` (`:503`) — **ไฟล์นี้ MCPE ใช้ร่วมด้วย ห้ามลบมั่ว** |
| `horizon-client-render/src/android_controls/editor.rs` | ตัวแก้ layout รายสไตล์ (`:242,245,271,280,619,834`) |
| `horizon-client/src/android_control_theme.rs` | ธีมของ GoyControl (ไฟล์นี้น่าจะลบได้ทั้งไฟล์) |
| `horizon-client/src/android_control_ui.rs` | `goy_mode` (`:1832`), `is_goy_system` (`:1651`), HUD จอยนิรนาม + ปุ่มนิ่ง (`:1632,1666,1701`), `mouse.virtual.toggle` (`:71,571`), `SetControlStyle` (`:160`) |
| `horizon-client/src/game/mobile_controls.rs` | 3 จุด (`:201,1224,1286`) |

**ที่เหลือจากการ grep:** `p.use_goy_style` (ธงระดับ preset/โปรไฟล์), `Settings::default_for_style(style)`, `Settings::list_presets(path, style)`

**สิ่งที่ต้องรักษาไว้ (โหมด MCPE):** `Mode::{Crosshair, Tap, Dpad}` ใน `layout.rs`, ปุ่ม custom ของ MCPE (`TouchControls::draw_custom` / `text_button`), ตัวแก้ layout ของ MCPE, preset ของ MCPE

### แผน (แยกเป็น 4 PR เล็กกว่ารวมเป็นก้อนเดียว)

1. **สำรวจและล็อกพฤติกรรมก่อนแตะ**
   - ทำ checklist ว่าตอนนี้ MCPE ทำอะไรได้บ้าง (จอย/D-pad/แตะ, ปุ่ม custom, ปุ่มเมนูลอย, virtual mouse)
   - ตรวจว่ามี preset/ไฟล์ layout ของ GoyControl ค้างใน `packaging/touch` หรือโฟลเดอร์ตั้งค่าผู้เล่น
2. **PR1 — ตัดทางเข้าและย้ายผู้ใช้**
   - เอาตัวเลือก `GoyControl` ออกจาก UI ทุกหน้า
   - migration ตอนโหลด: ค่า `control_style` ที่เป็น `GoyControl` → `Mcpe` (เก็บ layout ที่ผู้ใช้ปรับไว้เท่าที่ย้ายได้)
   - เพิ่มข้อความแจ้งครั้งเดียวว่าระบบ GoyControl ถูกเอาออกแล้ว
3. **PR2 — ตัด render path**
   - `android_control_ui.rs`: รวม `is_goy_system` / `goy_mode` / HUD จอย+ปุ่มเข้าเป็น path MCPE เดียว
   - `mobile_controls.rs`, `android_controls.rs`: ตัด `== ControlStyle::GoyControl` ทุกจุด (รวม `:2020` ที่บังคับเปลี่ยนสไตล์)
   - ตัด `mouse.virtual.toggle` ถ้าพบว่ามีเฉพาะ GoyControl (ยืนยันก่อน)
4. **PR3 — ลบของตาย**
   - ลบ `android_control_theme.rs`, ไฟล์/ส่วน editor ของ GoyControl, `use_goy_style`, `SetControlStyle`
   - ตัดสินว่าจะเก็บ `enum ControlStyle` ไว้เหลือ `Mcpe` ตัวเดียว (แก้น้อย) หรือลบ enum ทิ้ง (โค้ดสะอาดกว่าแตะหลายไฟล์) — **แนะนำ: เก็บไว้ก่อนใน PR3 แล้วค่อย inline ใน PR ทำความสะอาด**
5. **PR4 — กวาด**
   - `grep -ri "goy"` ต้องเหลือศูนย์ (ยกเว้น changelog)
   - อัปเอกสาร/โน้ตที่อธิบายระบบปุ่ม

### ผลข้างเคียงที่ต้องจัดการ

| เรื่อง | วิธีจัดการ |
|---|---|
| ผู้ใช้ GoyControl สูญเสีย layout ที่ทำไว้ | migration ย้ายเท่าที่ย้ายได้ + แจ้งครั้งเดีียว |
| preset/ไฟล์ layout ของ GoyControl ค้าง | ตรวจ `packaging/touch` และโฟลเดอร์ตั้งค่า แล้วลบ/เพิกเฉยอย่างตั้งใจ |
| layout นำเข้าจาก Zalith/Mojo/Pjav (starling รองรับ) | ตัดสินใจว่ารองรับในโหมด MCPE ไหม — ถ้าใช่ เอาเป็นงานเสริมตามตาราง 1.2 |
| `custom.rs` ใช้ร่วมสองสไตล์ | ตรวจทุกจุดว่าเป็น branch ของ GoyControl ล้วนก่อนลบ |

### เกณฑ์ผ่าน

- `grep -ri "goy" crates/` → 0
- ผู้ใช้ที่เคยใช้ GoyControl เปิดเกมแล้วใช้ต่อได้ในโหมด MCPE ไม่เด้ง/ไม่ค้าง
- `cargo test` ผ่านทั้ง workspace + ทดสอบบนเครื่องจริง: จอย/D-pad/แตะ, ปุ่ม custom, ปุ่มเมนูลอย, virtual mouse

---

## 7. ลำดับรวมและ checklist ก่อนปิดแต่ละงาน

```text
งาน 1 dynamic light default  →  เปลี่ยน default + migration + วัด FPS
งาน 2 ใบไม้ (shader TML)     →  ถ่าย baseline → หาสาเหตุ → แก้จุดเดียว → เทียบ 4 ชุด
งาน 3 shader ลื่นที่สุด      →  วัด baseline → เก็บงานค้าง FPS_PLAN → ลดพิกเซล/fragment → วัดซ้ำ
งาน 4 LOD                    →  วัด baseline → พอร์ต starling ทีละจุด → ตั้งค่าเริ่มต้น → วัดซ้ำ
งาน 5 ถอด GoyControl         →  สำรวจ → PR1 ย้ายผู้ใช้ → PR2 ตัด path → PR3 ลบของตาย → PR4 กวาด
```

ทุกงาน:

- [ ] `cargo build` / `cargo test` ผ่านทั้ง workspace
- [ ] ไม่มีไฟล์ใน `work/Mod` ถูกแตะ
- [ ] ไม่มีการ deploy/jar อะไรเอง (ถ้าจะ deploy ต้องสั่งเอง)
- [ ] commit แยกเป็นจุด ๆ ไม่รวมก้อนเดียว
- [ ] ถ้าแตะค่าที่แคชอยู่ → จัดการแคช/เลข version ตามนั้น
- [ ] บันทึกผลก่อน/หลัง (ตาราง FPS หรือภาพเทียบ) ลงในเอกสารของงานนั้น
- [ ] งานที่แตะ shader/การวาด (งาน 2, 3, 4) → ต้องมีตาราง ms/เฟรมต่อพาส + 1 % low ก่อน/หลัง และภาพยืนยันว่าหน้าตาไม่เปลี่ยน

---

## 8. ความเสี่ยง

| ความเสี่ยง | ลดอย่างไร |
|---|---|
| starling ในเครื่องเก่ากว่า `v0.9.3` → port ของผิดรุ่น | `git fetch --tags` แล้วเทียบจากแท็ก `v0.9.3` เสมอ |
| สองฝั้งแก้ LOD คนละทางมาแล้ว → copy ทั้งไฟล์แล้วพัง | port เป็นจุด ๆ ตามตาราง 1.3 เท่านั้น พร้อม benchmark ก่อน/หลัง |
| ตัด GoyControl แล้วพลาด branch ที่ใช้ร่วมกับ MCPE | PR แยกเล็ก ๆ + checklist พฤติกรรม MCPE ในขั้น 6.1 |
| default dynamic light ทำเครื่องต่ำตก FPS | วัดก่อน + ย้อน `MAX` หรือระยะแสงได้โดยไม่ต้องปิดระบบ |
| งาน 1 (dynamic light) เพิ่มต้นทุน fragment แล้วไปกินผลของงาน 3 (ความลื่น) | วัดทั้งสองงานบนตาราง baseline เดียวกัน ห้ามวัดแยกคนละรอบ |
| แก้ใบไม้ผิดจุด (แก้แล้วไม่หาย) | บันทึกค่า 6 ตัวแปรทุกครั้งที่ถ่ายภาพเทียบ |


---

## 9. สถานะงานและหลักฐาน (อัปเดต 20 ธ.ค. 2026)

### 9.1 commit ทั้งหมดในเครื่อง (ยังไม่ push)

| งาน | commit | ข้อความ |
|---|---|---|
| 5 | `9e0ae19` | controls: remove alternate joystick style and migrate layouts to MCPE |
| 1 | `e867d80` | extras: enable dynamic lights by default and migrate old files once |
| 2 | `4a090a8` | terrain: match vanilla 0.1 cutout alpha for thick leaves |
| — | `e3318f2` | docs: note removal of the alternate touch control style in release notes |
| 4 | `c595207` | lod: port kept tiles, zoom aim, return, detail budget and thread sizing from starling |
| 4 | `3f6665c` | extras: add lodZoomDetail key and wire zoom aim into the far plan |
| 4 | `7a94aa5` | graphics: enable far terrain and entity culling on mobile defaults and expose LOD rows |
| 3 | `433a5e9` | flatten: skip re-uploading unchanged section origins and ranges |
| — | `72a1a53` | docs(plan): record completed work, tests and evidence gaps for all five items |
| — | `e109dbf` | fix: restore production behavior found by the workspace tests |
| — | `99dc201` | naga: port quad swap builtins, member access lowering and 2-D subgroup validation from starling |
| — | `7f538ff` | theme: raise dark danger contrast to WCAG AA and refresh generated tokens |
| — | `92977e5` | tests: adapt stale snapshot tests to current TML APIs |
| — | `afa417c` | docs(plan): record green workspace tests, new fixes and remaining device blockers |
| — | `d139f3e` | graphics: add an in-game LOD switch and draw the saved distance |
| — | `8dd0030` | android: 1.0.162 (177) |

### 9.2 งาน 1 — Dynamic light เปิดเป็นค่าเริ่มต้น

- `Extras::VERSION = 1`, `dynamic_lights: true` เป็นค่าเริ่มต้น
- migration ครั้งเดียว: ไฟล์ที่ไม่มี `version` ถูกสวิตช์ `dynamicLights` เป็น true หนึ่งครั้งแล้วเขียน `version:1`; `version:1` ที่ผู้ใช้ตั้ง `dynamicLights:false` เองยังเป็น false
- `serialize()` เขียน `version`; tooltip ใน `en_us.json` ขึ้นต้น "On by default."; `ROADMAP.md` อัปเดตแล้ว
- ทดสอบ: `extras::tests` 7 passed (รวม round-trip ของ `lodZoomDetail` และ migration)
- ยังไม่ได้ทำ/วัด: FPS เครื่อง mid/low-end ตอนถือคบไฟ; ไฟล์ภาษาอื่นนอกจาก `en_us.json` ยังใช้ข้อความ tooltip เดิม (fallback เป็นอังกฤษ)

### 9.3 งาน 2 — ใบไม้หนาแบบ vanilla (shader ของ TML เอง)

- `terrain.wgsl`: เปลี่ยน alpha test จาก `0.5` เป็น `CUTOUT_ALPHA: f32 = 0.1` ที่จุด discard ทั้ง 4 จุด (ตรงกับ vanilla `terrain.fsh`) และคงบิต 15 ของ layer สำหรับใบไม้ทึบ (forceOpaque) ไว้
- path ของ shader pack ถูกถอด/ทำให้ inert ไปก่อนหน้านี้แล้ว (`275e351`, `fc892c8`, `ba8f1fe`, `95a50aa`, `ad71ea0`); ตัวเลือก `cutout_leaves`/`leaf_culling` และ preset ไม่ถูกแก้ในงานนี้
- ยังไม่ได้ทำ/วัด: ภาพเทียบ 4 ชุด {ใกล้, ไกล} × {Performance, Quality} เทียบ vanilla บนเครื่องจริง — ไม่มี baseline/after image ในสภาพแวดล้อมนี้

### 9.4 งาน 3 — ปรับ shader TML ให้ลื่นที่สุด

**ทำแล้ว (ความเสี่ยงต่ำ ไม่ rewrite shader):**

- P2.7: `apply_mobile_defaults` ตั้ง `entity_culling = EntityCullingMode::Asynchronous` ทุก tier ของมือถือ (ค่า default เดสก์ท็อปยังเป็น `Off`)
- P2.8: `gfx.rs` + `gfx/flat.rs` — เก็บสำเนา `origins`/`origin_data`/`range_data` ที่ส่งขึ้น GPU ล่าสุด แล้วข้าม `uploads.buffer` เมื่อข้อมูลเฟรมนี้ไม่เปลี่ยน (บังคับส่งใหม่เมื่อ buffer ถูกสร้างใหม่/`clear()`)
- ตรวจสถานะของที่เหลือในแผนแล้ว **ไม่ต้องแก้เพิ่มหรือถูกตัดสินไปแล้วในประวัติ repo**:
  - `5874019` ล็อก Present Mode เป็นอัตโนมัติตาม surface, Frame Pacing เป็น Efficient, Graphics API เป็น Vulkan (ยังมี fallback OpenGL ตอน init ล้มเหลว), ถอด FXAA/TAA/TAA upscaling และแถว UI ออก
  - `resolution_scale` ยังเป็นตัวเลือกผู้เล่น (มือถือ default 100%), `FrameGeneration::ALL` มีแค่ `Off` (FSR 3.1 ยังไม่เปิดขาย — ยังไม่มีผลวัด input lag/1% low)
  - ระบบ shader pack ถูกถอด/inert → งาน shader variant/คอมไพล์ทีละโปรแกรมของ starling ไม่เข้าเงื่อนไข
  - `terrain.wgsl`: `discard` ของ cutout เกิดก่อน `solid_finish` (แสง emission/fog); `dynamic_block_light` วนตาม `globals.time.z` (0 เมื่อ dynamic light ปิด) สูงสุด 16 แหล่งต่อ vertex — **ไม่ได้แก้ shader เพิ่ม** เพราะไม่มีผลวัดรองรับ
- ทดสอบ: `graphics::tests` 13 passed; `extras::tests` 7 passed; `lod::tests` 46 passed / 4 ignored
- ปัญหาเดิมของ snapshot ได้รับการจัดการแล้ว (commit `e109dbf`, `99dc201`, `7f538ff`, `92977e5`):
  - แทนที่การปิดโมดูลเทสต์ชั่วคราวด้วยการแก้เทสต์เก่าให้ตรง API ปัจจุบัน และลบเทสต์ที่อ้างฟีเจอร์ที่ TML ถอดออกจริง (compact mesher, TerrainSource, terrain-model overlays, OptiFine/CIT, BlueMap UI, `docs/horizon-ctl-commands.md`, native-hooks catalog/fragments)
  - แก้บั๊ก production จริงที่เทสต์จับได้ (`e109dbf`): bulk `summarize` ต้องเรียก `light_open_water(kinds)` เหมือน `Column::from_chunk`; `SkinFrame::truncate` ต้องทิ้ง span เกิน vertex ที่ตัด; `H::BlueMapAutoDetect` ต้องมี arm ใน `Item::switch`; `Bundled` serve `ms_my`; ป้าย `en_us`/`de_de`; `starling_releases` เลือก ABI แม่นยำ
  - พอร์ตเฉพาะ fix จาก starling naga (`99dc201`) โดยคงแพตช์เฉพาะของ TML ไว้: quad swap builtins (`subgroupQuadSwapHorizontal/Vertical/Diagonal`), `Select` member lowering ผ่าน `AccessBase` (fix `.length()` ของ runtime array ใน named block), และถอดการตรวจ subgroup built-in ใน workgroup 2 มิติ
  - `horizon-theme` (`7f538ff`): `DARK.danger` จาก `0xf07a68` → `0xf68876` ให้ contrast บน `plate` (`#38383a`) ผ่าน 4.5:1 (4.28 → 4.85) และ regenerate `tokens.css` (radius เป็น 0 ตามของเดิม)
- **ผลเทสต์ทั้ง workspace (20 ธ.ค. 2026):** `cargo test --offline --workspace -j1 --no-fail-fast` ผ่านทุก target — **5007 passed, 0 failed, 86 ignored** (91 test-result blocks ok; log `/tmp/opencode/workspace-tests5.log`); `cargo test --offline -p horizon-client-render --lib -j1` ได้ 1375 passed, 0 failed, 46 ignored

**ยังไม่ได้วัด (ต้องมีเครื่องจริง):**

| ตัวชี้วัด | สถานะ |
|---|---|
| FPS เฉลี่ย / 1% low / frame-time deviation เทียบ baseline (≥ 2 สเปก, 3 สถานการณ์) | ไม่มีข้อมูล |
| เวลาต่อพาส (World/Flatten/Hand/Post/HUD) ก่อน/หลัง | ใช้ตัวเลขเดิมใน `FPS_PLAN.md` เท่านั้น ยังไม่มีการวัดใหม่ |
| จำนวน draw/เวลา GPU จาก entity culling และการข้าม upload | ไม่มีข้อมูล |
| ต้นทุน dynamic light ตอนเปิดเป็นค่าเริ่มต้นต่อ fragment/vertex | ไม่มีข้อมูล |
| ภาพยืนยันหน้าตาไม่เปลี่ยน | ไม่มีภาพ |

### 9.5 งาน 4 — LOD: พอร์ตจาก starling v0.9.3

**พอร์ตแล้ว (ทีละจุดจากแท็ก `v0.9.3`):**

- `lod/kept.rs` เหมือน starling ทุกไบต์ (ตรวจ `diff` = 0): kept-tile cache, budget, คืน tile ตามลำดับ finest-first
- `ZoomAim` (`MAX_ZOOM_BOOST = 3`, `ZOOM_YAW_STEP = 5.0`, `covers`), `Plan` รองรับ `aim`/hold, `Lod::update(..., aim)`, `Game::zoom_magnification` + `Game::lod_aim`
- `DETAIL_BUDGET` ผ่าน `detail_backlog` (`take_summary`/`apply_summary`, กันคำขอถัดไปเมื่อเกินงบ), `RETURN = (20, 19)`, `RETURN_BACKLOG = 32`, `RETURN_FINE_LEVEL = 4`, `RETURN_SEAM_WAIT = 10s`, `kept`/`returning`/`returned_at`, `over_covered`, `seam_open`, `bring_back`, `replan`
- `request_detail` กัน backlog, `request_samples` ข้าม kept + `try_lock`, `refresh`/`resample_over` `kept.forget`
- extra `lodZoomDetail`: field/default/parse/serialize เป็น key-only (ไม่อยู่ใน `Extras::rows()` เหมือน starling; หน้า TML Extras ถูกถอดไปก่อนแล้ว)
- thread sizing: `sampling_threads` (>=8: `(cores*2/3).min(8)`, <8: `(cores/4).clamp(1,3)`) และ `meshing_threads` (`cores - (sampling+1)` clamp 1..16) พร้อมคอมเมนต์ตารางวัดจริง 12 thread ของ starling และเทสต์ invariant
- ค่าคงที่ที่คงไว้ตามของ TML พร้อมเหตุผลในคอมเมนต์: `SAMPLE_JOBS = 16`, `QUEUED_PER_SAMPLER = 64`, `HELD_SAMPLE_STEP = 250ms` — ของ starling (4/32/500ms) ไม่มีผลวัดบนอุปกรณ์ TML จึงไม่ก๊อปตาม
- ค่าเริ่มต้น/UI: `apply_mobile_defaults` ตั้ง `lod_distance = 128` (เดิม 0 = ปิด) และ `far_detail = Mobile` ทุก tier; `graphics_ui::rows()` แสดงแถว LOD Distance และ Far Detail พร้อมคำอธิบาย (รวมเพดาน 128 chunks บน integrated GPU และข้อความ suggested Reduced ตาม `reduced_far_detail_suggested`) — commit `7a94aa5` (หมายเหตุ: ก่อน §9.7 ค่านี้ยังไม่มีผลจริงเพราะ `far_terrain_choice()` คืน 0)
- ยังไม่พอร์ต (ต่างจาก starling โดยเจตนา): โมดูล `bake`, `detail`, `packed`, `samples` (`mesh_samples`/`sync_sample`), `step_behind`/`far_terrain_current`/`far_terrain_behind` (TML ใช้ `behind_server()`), `detail_widths`, `near_loading` atomic, และ `self.mesh_samples.retain(...)` ใน `replan`; เทสต์ starling 6 ตัวที่ต้องใช้ของเหล่านี้ไม่ได้พอร์ต
- เทสต์: เพิ่มเทสต์ starling 7 ตัว (zoomed view, slight zoom, cone turn, plan ahead, split tile, summary budget, return coarse-first) — `lod::tests` 46 passed / 4 ignored / 0 failed; `lod::kept::tests` 4 passed

**ยังไม่ได้วัด (ต้องมีเครื่องจริง):**

| ตัวชี้วัด | สถานะ |
|---|---|
| `lod_grid_bench` / FPS / RAM / VRAM ที่ RD 16, 24, 32 × FarDetail 3 ค่า | ไม่มีข้อมูล |
| ทดสอบเลื่อนไปมา/ซูมตามขอบ chunk บน ≥ 2 สเปก (ภาพกระตุก/ขอบแตก/tile ค้างเบลอ) | ไม่มีข้อมูล |
| ผลของ `lod_distance = 128` + `far_detail = Mobile` ต่อ FPS เทียบค่าเดิม `lod_distance = 0` | ไม่มีข้อมูล |

### 9.6 งาน 5 — ถอด GoyControl

- `grep -ri "goy" crates/` → 0
- `ControlStyle` เหลือ variant เดียว `Mcpe`; `Settings` มี custom `Deserialize` แปลงสไตล์ใดก็ตามเป็น `Mcpe`; `Settings::legacy_style_notice` ถูกตั้งเมื่อ JSON เดิมมี `control_style` ไม่ใช่ `"mcpe"` (ไม่สนตัวพิมพ์) แล้วแสดง toast ครั้งเดียวใน `mobile_init` ("Controls updated" / "The old joystick control style was removed. Your layout now uses MCPE.") ล้างธงและบันทึก
- เก็บ `android_control_theme.rs` (ใช้ร่วม), คง token `mouse.virtual.toggle` และพฤติกรรมเป็น `in_game_mouse`; คงปุ่ม custom, เมนูลอย, virtual mouse และ layout editor ของ MCPE
- `cargo check --offline -p horizon-client-render -p horizon-client` ผ่าน และ `cargo test --offline --workspace -j1 --no-fail-fast` ผ่านทั้ง workspace แล้ว (ดู §9.4)
- ยังไม่ได้ทำ/วัด: checklist บนเครื่องจริง (จอย/D-pad/แตะ, ปุ่ม custom, เมนูลอย, virtual mouse) — ไม่มีอุปกรณ์ในสภาพแวดล้อมนี้

### 9.7 งานเสริม — ปุ่มเปิด/ปิด LOD และเวอร์ชัน 1.0.162 (177)

- **แก้ช่องว่างที่ทำให้ LOD ไม่ทำงาน:** `Game::far_terrain_choice()` เดิมคืน `(0, coarseness)` ตายตัว ทำให้ `lod_distance = 128` ใน §9.5 ไม่มีผลจริง เปลี่ยนเป็นใช้ `g.lod_distance` ตามที่ผู้เล่นเลือก โดยจำกัดไม่เกินข้อเสนอของเซิร์ฟเวอร์ (`g.lod_distance.min(offer.distance)`) ตาม starling และคืน 0 เมื่อสวิตช์ปิด
- **สวิตช์ LOD:** เพิ่ม `Graphics::lod` (ค่าเริ่มต้น `true`) และ `Graphics::lod_on()` = `lod && lod_distance > 0`; เขียน/อ่านคีย์ `lodEnabled` ใน `horizon-graphics.txt` (ไฟล์เก่าที่ไม่มีคีย์ได้ `lod: true`); การปิดไม่ลบ `lod_distance` เพื่อเปิดกลับที่ระยะเดิมได้
- **ปุ่มในเกม 2 ทาง ใช้ `Game::toggle_lod()` เดียวกัน:**
  - ปุ่ม `LOD` ต่อจาก `Keys` ในแถวเครื่องมือบนซ้าย (แสดง `LOD*` เมื่อเปิด)
  - แถวสวิตช์ "Far Terrain (LOD)" ใน TML Control Hub แท็บ General ใต้ In-Game Animations
  - toggle บันทึก `options.txt` + `horizon-graphics.txt` ผ่าน `Settings::save` และเรียก `apply_settings()`; มีผลทันทีเพราะ LOD อ่าน `far_terrain_choice()` ทุกเฟรม (`prepare_lod` ล้างไทล์เมื่อระยะเป็น 0)
- **ความสอดคล้องของค่า:** เปิดกลับเมื่อระยะเป็น 0 จะตั้ง 128 chunks; สไลเดอร์ LOD Distance ที่ 0 ปิดสวิตช์; คำสั่ง `lod-distance` ตั้ง `lod = n > 0`; graphics preset ไม่แตะสวิตช์/ระยะ
- **Video Settings:** เพิ่มแถว `LOD: On/Off` ในหน้า General เหนือ LOD Distance; ป้าย en_us/de_de ครบ (เทสต์ตารางภาษาผ่าน)
- **เวอร์ชัน:** `packaging/android/build_apk.py` → `VERSION_NAME = "1.0.162"`, `VERSION_CODE = 177` (จาก 1.0.161 / 176)
- **เทสต์ใหม่:** `lod_switch_is_persisted_and_keeps_its_distance`, `lod_toggle_switches_far_terrain_without_losing_its_distance`, ปุ่ม `LOD` ใน `mcpe_extra_keys_leave_a_separate_slot_for_the_control_hub`, และ mobile default ต้องเป็น `lod_on()`
- **ผลเทสต์:** `cargo test --offline --workspace -j1 --no-fail-fast` → **5007 passed, 0 failed, 86 ignored** (log `/tmp/opencode/workspace-tests5.log`); `horizon-client-render --lib` → 1375 passed, 0 failed, 46 ignored; `android_control_ui` 21 passed; `lod` 74 passed / 4 ignored (render) และ 12 passed / 4 ignored (client)
- **ยังไม่ได้ทำ/วัด:** แตะปุ่ม LOD บนอุปกรณ์จริง, FPS/RAM เมื่อเปิด-ปิด LOD, และการวางปุ่มบนจอแคบกว่า 400 หน่วย logical (ทดสอบพิกัดที่ 400×240 แล้ว)

### 9.9 งาน 6 — shader pack: fog ตาม LOD, ไฟไดนามิก, ใบไม้สว่างเกิน, เมฆ, SMP hub

- **`far` ตามระยะ LOD:** `pack_uniforms.rs` เปลี่ยน `"far"` จาก `frame.detail_distance` เป็น `frame.distance` (ระยะที่เฟรมวาดจริง = LOD reach เมื่อเปิด, เท่า `detail_distance` เมื่อปิด) เพื่อให้ fog/หมอกขอบฟ้าของแพ็กคลุมพื้นดินไกลด้วย; เทสต์ `far_reaches_the_lod_terrain`
- **ไฟไดนามิกของ TML Extras ใต้แพ็ก:** โมดูลใหม่ `gfx/pack_dynamic_light.rs` (`declarations()` + `body()`) ส่ง `horizonDynamicLightCount`/`horizonDynamicLight0..15` เป็น uniform และยก `hz_MultiTexCoord1.x` (block light 16 ต่อระดับ) ใน vertex body ของ `pack_atlas::terrain_inputs` และ `pack_entities::inputs` (มือใช้ชุดเดียวกับ entity); เทสต์ `one_statement_per_light`
- **บั๊ก translator ที่เจอระหว่างทาง:** `GbuffersInputs::declarations` มี loose uniform ปนอยู่แล้ว emit ลง header เป็น GLSL 450 ที่ต้องมี `layout(binding=)` → naga ปฏิเสธ `uniform/buffer blocks require layout(binding=X)`. แก้ด้วย `split_loose_uniforms` ใน `horizon-shaders/src/translate/mod.rs` ย้าย loose uniform (ไม่ใช่ sampler/image/ไม่ใช่ `layout`) เข้า uniform block พร้อมคงรูป array (`vec4[4]`)
  - รอบแรกยังพังกับ entity เพราะฟังก์ชัน `hz_velocity(...) { ... }` ลงท้ายด้วย `}` ไม่มี `;` ตัวแยกจึงตัดไม่ขาด; เพิ่มการ flush ที่ `}` ระดับบนสุดเมื่อตัวถัดไปไม่ใช่ `;` (block/struct ยังเป็น `};` ตามเดิม)
  - เทสต์: `game_declaration_uniforms_join_the_uniform_block`, `game_declaration_uniforms_after_a_function_join_the_uniform_block`, `bundled_terrain_takes_the_dynamic_light_snippet`
- **ใบไม้ร่วงสว่างเกิน:** `gfx.rs` (~7609) เดิมเป็น `true && true && ...` ตั้ง `hdr.lighting` เปิดเสมอ เปลี่ยนเป็น `self.pack_post.is_none() && ...` ให้ mark ของ HDR ปิดเมื่อมีแพ็ก (แพ็ก grade เฟรมเอง) เหมือน starling; เป็นสาเหตุที่แสงซ้อนกับใบไม้โปร่งแสง
- **เมฆ:** `TML-Bliss-Light.zip` เพิ่ม `shaders/gbuffers_clouds.vsh`/`.fsh` (โปรแกรมสไตล์วานิลลา: sample `texture`, ลงเงาตาม `gl_Color`, จางตาม `fogEnd`) เอนจินข้ามการวาดเมฆเองเมื่อ `hides_clouds`; เพิ่ม `gfx/pack_post/bundled_pack_tests.rs` แปลงแพ็กที่ ship จริงทั้ง 3 โฟลเดอร์ (มิติ) และเมฆ
- **SMP hub เฉพาะ `timesmp openworld`:** `remote.rs` เพิ่ม `on_timesmp_openworld()` (แท็บ header แบรนด์ Time SMP + command tree มี `/queue` ไม่มี `/map`) และ `refresh_smp_hub()` เรียกจาก `C::TabList`/`C::Commands` และรีเซ็ตตอน disconnect; `android_control_ui.rs` มีตาราง `SMP_BUTTONS(_OPENWORLD)` และ `SMP_ROW3(_OPENWORLD)` ใช้ทั้งเส้นวาดและเส้นแตะ (openworld ได้ `/queue`, `/skin`, `/pregen`, `/timesmp` แทน `/world`, `/img`, `/map`, `/duel`)
- **Improved Transparency:** ถอดแถว "Textures" ใน `graphics_ui.rs` และ arm ของ `Item::Vanilla(Opt::ImprovedTransparency)`; คง option, settings, runtime OIT และ debug key ไว้
- **ผลเทสต์:** `cargo test --offline --workspace -j1 --no-fail-fast` ผ่านทั้ง workspace (ไม่มี target ล้ม); `horizon-client-render --lib` → 1379 passed, 0 failed, 46 ignored; `horizon-shaders --lib` → 264 passed, 0 failed, 3 ignored; `horizon-client-lib` android_control → 29 passed
- **commit:** `44b6a14`, `73dea59`, `67cf28e`, `9bd4485`, `0a6be95`, `e942692`, `7b74eab`
- **ยังไม่ได้ทำ/วัด:** ภาพยืนยันเมฆ/ใบไม้บนอุปกรณ์จริง, FPS และค่าใช้จ่ายของ dynamic light ใต้แพ็ก, การยืนยันสัญญาณ openworld กับเซิร์ฟเวอร์จริง (ยังไม่มี brand packet ที่ชัดเจน) — host นี้ headless ไม่มี GPU/อุปกรณ์ Android

### 9.10 Play Protect เตือนหลังอัปเดต — APK ทุกตัว debuggable — เวอร์ชัน 1.0.163 (178)

**อาการ:** ผู้ใช้ติดตั้ง rุ่นใหม่แล้ว Play Protect ขึ้นเตือน ทั้งที่รุ่นก่อนหน้าไม่เตือน

**การตรวจ:** แกะ `AndroidManifest.xml` (binary AXML) ของ APK ที่ปล่อยจริง 5 รุ่น (`v1.0.130-142`, `v1.0.151-172`, `v1.0.152-175`, `v1.0.161-205`, `v1.0.162-207`) พบ `android:debuggable="true"` ในทุกไฟล์; `1.0.161` กับ `1.0.162` ต่างกันแค่ `versionCode`/`versionName`; ลายเซ็นเหมือนกันทุกตัว (cert SHA-256 `61781b8c…e3ae42da`, Sig v2 `0x7109871a` + v3 `0xf05368c0`, alias `tml-release`) → **ไม่ใช่ปัญหาการเซ็นชื่อ** แต่เป็น manifest ที่ debuggable

**สาเหตุ:** `packaging/android/build_apk.py` ใส่ `--debug-mode` ให้ `aapt2 link` ทุกครั้งที่ env `HORIZON_ANDROID_KEYSTORE` ว่าง และ CI (`.github/workflows/android.yml`) ไม่ได้ตั้ง env นี้ ใช้ `packaging/android/release.keystore` แทน → release ทุกตัวที่ปล่อยออกไป debuggable

**วิธีแก้:**
- ลบ `--debug-mode` ออกถาวร ไม่ผูกกับ keystore อีก (APK ที่สคริปต์นี้สร้างทุกตัวติดตั้งโดยผู้เล่น จึงห้าม debuggable)
- เพิ่ม `release_keystore()` คืน `(keystore, alias)` โดยนับ repo `release.keystore` (alias `tml-release`) เป็น release key, คืน `(None, None)` เมื่อไม่มีทั้ง env และ repo keystore; ใช้ทั้งใน `sign()` และที่ complaint เดิมของ `--debug-mode`
- เอกสารหัวไฟล์: ลำดับการเซ็น = `HORIZON_ANDROID_KEYSTORE` → `release.keystore` → debug key ใน `target/android`
- ตรวจแล้วว่าไม่มีโค้ดพึ่ง debuggable (`StarlingActivity.java:901` เป็นเพียงคอมเมนต์; `releaseBuild()` คืน `true` ตรง ๆ)

**ผลเทสต์:** `cargo test --offline --workspace -j1 --no-fail-fast` → 5013 passed, 0 failed (exit 0; log `/tmp/opencode/workspace-tests-163.log`); `python3 -m py_compile packaging/android/build_apk.py` ผ่าน

**ผลที่ต้องยืนยัน:** manifest ของ APK ที่ CI ปล่อยเป็น `v1.0.163-*` ต้องไม่มี attribute `debuggable`; ยังไม่ได้ยืนยันว่า Play Protect เลิกเตือนบนเครื่องจริง (host headless ไม่มีอุปกรณ์) — ต้องให้ผู้ใช้ติดตั้งรุ่นใหม่แล้วสังเกต

### 9.8 checklist §7 สรุป

- [x] commit แยกเป็นจุด ๆ (ดูตาราง §9.1)
- [x] ไม่มีไฟล์ใน `work/Mod` ถูกแตะ
- [x] ไม่มีการ deploy/jar อะไรเอง
- [x] ปุ่มเปิด/ปิด LOD (แถวเครื่องมือ + Control Hub + Video Settings) และเวอร์ชัน `1.0.162 (177)` — commit `d139f3e`, `8dd0030`; ผลเทสต์ดู §9.7
- [x] `cargo build` / `cargo test` ผ่านทั้ง workspace — `cargo test --offline --workspace -j1 --no-fail-fast`: 5007 passed, 0 failed, 86 ignored (log `/tmp/opencode/workspace-tests5.log`); commit งาน LOD `d139f3e` และเวอร์ชัน `8dd0030`
- [x] push ขึ้น `origin/main` ตามคำสั่งผู้ใช้ (token ของบัญชี `TimeAndTimeStudio`; `.ghtok` เดิมหมดอายุ 401)
- [ ] ตาราง ms/เฟรมต่อพาส + 1% low ก่อน/หลัง และภาพยืนยันหน้าตาไม่เปลี่ยน (งาน 2, 3, 4) — ต้องวัดบนเครื่องจริง ยังไม่มีในสภาพแวดล้อมนี้ (headless ไม่มี GPU/Android device; `lod_grid_bench` ต้องมี resource/worldgen directory ที่ไม่มีบน host; `tools/pr_ready.py` ไม่มีใน checkout)
- [ ] ทดสอบพฤติกรรม MCPE บนเครื่องจริง (งาน 5) — ต้องมีอุปกรณ์จริง
