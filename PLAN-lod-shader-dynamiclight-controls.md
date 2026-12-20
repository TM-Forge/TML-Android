# แผนงาน: LOD, ปรับปรุง shader (ใบไม้หนาแบบ vanilla), Dynamic light เปิดเป็นค่าเริ่มต้น และถอดระบบ JoyControl

> **สถานะ:** ร่างแผนเพื่อทบทวนและอนุมัติ (ยังไม่เริ่มแก้โค้ด)
> **ที่เก็บโค้ด:** `work/TML-Android` (fork ของ TML / Horizon — Minecraft Java 26.3 บน Rust)
> **อ้างอิงที่ศึกษา:** <https://github.com/starling-client/starling> และ release `v0.9.3` (17 ธ.ค. 2026)
> **หลักการ:** ไม่มีงานไหนแตะ `work/Mod` (ฝั่งเซิร์ฟเวอร์) และไม่มีงานไหน deploy อะไรเองโดยไม่สั่ง

---

## 0. สรุปสั้น — 4 งาน

| ลำดับ | งาน | ขนาด | ผลที่ผู้เล่นเห็น |
|---|---|---|---|
| 1 | Dynamic light เปิดเป็นค่าเริ่มต้น | เล็กมาก | คบไฟ/ไฟฉายในมือเรืองแสงรอบตัวทันทีที่ติดตั้ง |
| 2 | แก้ใบไม้ให้หนาแบบ vanilla + ปรับ shader | กลาง | ใบไม้กลับมาทึบเท่า vanilla ทั้งใกล้และไกล |
| 3 | LOD: เปิดให้เต็มที่ + พอร์ตของที่ starling มี | ใหญ่ | ระยะมองไกลขึ้นโดย FPS ไม่ตก |
| 4 | ถอดระบบ JoyControl (GoyControl) ออก | ใหญ่ (ค้นโค้ดเยอะ) | เมนูตั้งค่าปุ่มสั้นลง เหลือ MCPE เดียว |

ลำดับที่แนะนำให้ทำจริงคือ **1 → 2 → 3 → 4** (งานเล็กก่อนให้เห็นผลเร็ว งานค้นโค้ดทำท้ายสุด)
แต่ถ้าจะเริ่มจาก LOD ตามที่สั่ง ก็สลับ 3 ขึ้นมาก่อนได้ — ทุกงานแยกกัน independently ทดสอบได้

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
| Graphics: Adreno 600–730 | shader pack คอมไพล์ทีละโปรแกรม (กัน driver crash ตอนโหลด pack) | งาน 2 | ตรวจ `horizon-shaders` ว่าคอมไพล์ทีเดียวหรือทีละโปรแกรม |
| Graphics: pack หนักเกินไป | driver ตาย → ปิด pack นั้น แทนที่จะปิดเกม | งาน 2 | ตรวจ catch path ตอนโหลด shader pack |
| Graphics: PowerVR | วิธี animate เท็กซ์เจอร์อีกแบบ (กันจอดำ) | งาน 2 | ตรวจว่าเราเจอไหม (เราใช้ Vulkan เป็นหลัก) |
| Graphics: Vulkan ใน launcher | เลือก Vulkan แล้วได้ Vulkan จริง | งาน 2 | ตรวจ launcher |
| Controls: จอย/เรือ | เรือวิ่งตรง ไม่เบี้ยวจากคันโยก และ server ดึงกลับ → ถามว่าจะขับคันโยกยังไง | งาน 4 (เหลือ MCPE) | บันทึกไว้ ใช้ได้เฉพาะโหมดจอยที่เหลือ |
| Controls: layout นำเข้า | Zalith Launcher 2 / MojoLauncher / PojavLauncher เก็บสี จอย ป้าย ตำแหน่งได้ 64 ปุ่ม | งาน 4 | ตรวจว่าต้องรองรับไหมหลังถอด GoyControl |
| Controls: Use/Attack on Toggle | แตะครั้งเดียวไม่วางบล็อกรัว ๆ | งาน 4 | ตรวจ path ของ toggle |
| Controls: เมาส์ปุ่มขวา | บางเครื่องส่งเป็นปุ่ม Back → ใช้ได้ | งาน 4 | ตรวจ key mapping |
| Controls: F2 | คีย์บอร์ดจอสัมผัส กด F2 ถ่ายจอ (เปิดแชทด้วย) | งาน 4 | เพิ่มเล็ก ๆ ได้ |
| New: เตรียมเกมต่อในพื้นหลัง | ออกจากแอประหว่างเตรียมไฟล์เกมได้ | เสริม | ตรวจว่าเรามีไหม |
| New: native mods อัปเดตเอง | อัปเดตจาก catalog | เสริม | **ยังไม่มี catalog** → ข้าม除非 เราเอา `starling-catalog` มาด้วย |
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

## 3. งานที่ 2 — ปรับ shader: ใบไม้หนาแบบ vanilla

### อาการที่พบ

เปิดตัวเลือก/ shader แล้ว **ใบไม้ดูบาง** (โปร่งกว่า vanilla) เป้าหมายคือให้กลับมา **หนา/ทึบเท่า vanilla fancy**

### จุดที่เป็นไปได้ทั้งหมด (ตรวจทีละข้อ อย่าเดา)

| # | สมมติฐาน | หลักฐานในโค้ด | ตรวจอย่างไร |
|---|---|---|---|
| 1 | preset ที่ใช้อยู่ปิด cutout ใบไม้ | `apply_preset` (`graphics.rs:1030-1047`) → `Preset::Performance` ตั้ง `cutout_leaves = false` ตัวอื่น `true` | ดู preset ปัจจุบันของผู้ทดสอบ แล้วเทียบ Performance กับ Balanced |
| 2 | `leaf_culling` ไม่ใช่ `Off` | `graphics.rs:380-400` — `Off` = "Every leaf face, as vanilla's fancy leaves draw them" (ค่าเริ่มต้น `streaming.rs:1067`) | ตั้ง `Off` แล้วเทียบ; ตรวจว่า preset/LOD ตั้งค่าอื่นแทนหรือไม่ |
| 3 | shader pack ใช้ alpha test สูงกว่า vanilla | built-in ตัดที่ `a < 0.1` เท่า vanilla (`core_shader.rs:571`); แต่ path ของ pack ใช้ค่าจาก pack (`translate/mod.rs:830-832`, `alphaTestRef` ที่ `custom.rs:89`) | เทียบ `alphaTestRef` ของ pack กับ 0.1 |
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
- `leaf_culling`, `cutout_leaves`, alpha test อยู่ในค่าที่ документว่าเป็นค่าที่ถูกต้อง
- FPS ไม่ตกจาก baseline เกินที่ตกลงไว้

---

## 4. งานที่ 3 — LOD: เปิดให้เต็มที่ + พอร์ตของ starling

### สถานะปัจจุบัน (ตรวจแล้ว — LOD **มีอยู่แล้ว** ไม่ใช่ของใหม่)

| ส่วน | ไฟล์ | หมายเหตุ |
|---|---|---|
| ระบบหลัก | `horizon-client-render/src/lod.rs` (~6,084 บรรทัด) | terrain ระยะไกลนอกรอบ chunk ที่โหลด |
| เมช/แคช | `lod/mesh.rs`, `lod/cache.rs`, `gfx/lod.rs` | `cache.rs` เท่ากันทุกตัวอักษรกับ starling |
| 生成 แบบ vanilla | `horizon-client/src/vanillagen/lod.rs` | |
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

## 5. งานที่ 4 — ถอดระบบ JoyControl (ชื่อในโค้ด: **GoyControl**) ออก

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

## 6. ลำดับรวมและ checklist ก่อนปิดแต่ละงาน

```text
งาน 1 dynamic light default  →  เปลี่ยน default + migration + วัด FPS
งาน 2 ใบไม้/shader           →  ถ่าย baseline → หาสาเหตุ → แก้จุดเดียว → เทียบ 4 ชุด
งาน 3 LOD                    →  วัด baseline → พอร์ต starling ทีละจุด → ตั้งค่าเริ่มต้น → วัดซ้ำ
งาน 4 ถอด GoyControl         →  สำรวจ → PR1 ย้ายผู้ใช้ → PR2 ตัด path → PR3 ลบของตาย → PR4 กวาด
```

ทุกงาน:

- [ ] `cargo build` / `cargo test` ผ่านทั้ง workspace
- [ ] ไม่มีไฟล์ใน `work/Mod` ถูกแตะ
- [ ] ไม่มีการ deploy/jar อะไรเอง (ถ้าจะ deploy ต้องสั่งเอง)
- [ ] commit แยกเป็นจุด ๆ ไม่รวมก้อนเดียว
- [ ] ถ้าแตะค่าที่แคชอยู่ → จัดการแคช/เลข version ตามนั้น
- [ ] บันทึกผลก่อน/หลัง (ตาราง FPS หรือภาพเทียบ) ลงในเอกสารของงานนั้น

---

## 7. ความเสี่ยง

| ความเสี่ยง | ลดอย่างไร |
|---|---|
| starling ในเครื่องเก่ากว่า `v0.9.3` → port ของผิดรุ่น | `git fetch --tags` แล้วเทียบจากแท็ก `v0.9.3` เสมอ |
| สองฝั้งแก้ LOD คนละทางมาแล้ว → copy ทั้งไฟล์แล้วพัง | port เป็นจุด ๆ ตามตาราง 1.3 เท่านั้น พร้อม benchmark ก่อน/หลัง |
| ตัด GoyControl แล้วพลาด branch ที่ใช้ร่วมกับ MCPE | PR แยกเล็ก ๆ + checklist พฤติกรรม MCPE ในขั้น 5.1 |
| default dynamic light ทำเครื่องต่ำตก FPS | วัดก่อน + ย้อน `MAX` หรือระยะแสงได้โดยไม่ต้องปิดระบบ |
| แก้ใบไม้ผิดจุด (แก้แล้วไม่หาย) | บันทึกค่า 6 ตัวแปรทุกครั้งที่ถ่ายภาพเทียบ |
