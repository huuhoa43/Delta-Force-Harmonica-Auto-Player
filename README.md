# 🎵 Delta Force Harmonica Auto Player v2.1

<p align="center">
  <a href="https://github.com/huuhoa43/Delta-Force-Harmonica-Auto-Player/releases/latest">
    <img src="https://img.shields.io/github/v/release/huuhoa43/Delta-Force-Harmonica-Auto-Player?style=for-the-badge&label=Latest%20Release&color=E8AE68&cacheSeconds=60" alt="Latest Release"/>
  </a>
  <a href="https://github.com/huuhoa43/Delta-Force-Harmonica-Auto-Player/releases">
    <img src="https://img.shields.io/github/downloads/huuhoa43/Delta-Force-Harmonica-Auto-Player/total?style=for-the-badge&label=Downloads&color=22C55E&cacheSeconds=60" alt="Total Downloads"/>
  </a>
  <a href="https://github.com/huuhoa43/Delta-Force-Harmonica-Auto-Player/releases/latest">
    <img src="https://img.shields.io/badge/Windows-3.7%20MB%20Standalone%20EXE-C88A4B?style=for-the-badge&logo=windows" alt="Windows EXE"/>
  </a>
  <a href="https://github.com/huuhoa43">
    <img src="https://img.shields.io/badge/Credit-huuhoa43-1B1714?style=for-the-badge" alt="Author"/>
  </a>
</p>

<p align="center">
  <b>Rebuilt from scratch in Rust + egui (Obsidian &amp; Burnished Gold Edition)</b><br/>
  <a href="#english">🇬🇧 English</a> • <a href="#tiếng-việt">🇻🇳 Tiếng Việt</a> • <a href="https://github.com/huuhoa43/Delta-Force-Harmonica-Auto-Player/releases/latest">📦 Download v2.1</a>
</p>

---

<a id="english"></a>
## 🇬🇧 English

<p align="center">
  <img src="docs/preview_en.jpg" alt="Delta Force Harmonica v2.1 — English UI &amp; Mini HUD" width="820"/>
</p>

> **TL;DR (Key Summary)**
> - **Zero dependencies**: Single `3.7 MB` `.exe` built in **Rust** — no Python, no Rust, no installer needed.
> - **Auto-Admin + Auto-Config**: Automatically requests Admin privileges for *Delta Force* and generates `config.json` with 4 built-in songs (*Chuot Xin An*, *TAKEDISKRUSH*, *BÀI CA ĐAU KHỔ CỦA KẺ CÔ ĐƠN*, **Rush E**) if missing.
> - **In-Game Ready**: Draggable click-through **Mini HUD** (opacity, marquee, countdown), **0ms Harmonica Audio Preview**, drag-and-drop **`.mid` importer**, **Discord Share Codes (`DFH1:...`)**, and **Combat Panic Stop (`1`/`2`/`3`)**.

### ✨ Features in v2.1
- **Obsidian & Burnished Gold UI**: Bilingual **English / Vietnamese** (remembers your choice), real-time gold audio visualizer, and custom HD Harmonica icon.
- **Click-Through Mini HUD Overlay**: Drag & lock position, adjustable **Opacity**, **Marquee** scrolling title, `3... 2... 1...` **Countdown**, and instant `F6`/`F7` sync.
- **0ms Harmonica Audio Preview**: Test speed & pitch through your speakers via Windows MIDI Synth before entering a match.
- **Smart MIDI Importer**: Drag & drop `.mid`/`.midi` files — **Auto-Trim**, **Multi-Track Selector**, **Arpeggio Mode (15ms)**, **Duplicate Detection**, and per-song **Transpose (-12..+12)**.
- **Discord Share Codes (`DFH1:...`)**: Copy a 1-line code and paste to share songs with friends in 1 second.
- **Combat & Safety**: **Combat Panic Stop (`1`/`2`/`3`)**, **Auto-stop on Alt+Tab**, **Only-in-Game Hotkeys**, **Humanize (±10ms)**, **System Tray**, **Live Recorder**, **Quick Note Editor**, **Favorites (`★`)**, **Tags**, **Shuffle / Auto-Next**, and **GitHub Auto-Updater**.

### ⌨️ Default Hotkeys & Harmonica Pitch Map
| Key | Action | Harmonica Mapping (38 Semitones) |
| :--- | :--- | :--- |
| **`F8`** | Play / Pause | Notes **`1–8`** → keys **`Z, X, C, V, B, N, M, ,`** |
| **`F6` / `F7`** | Previous / Next song | **Left Mouse** → Low octave (`-12`) · **Right Mouse** → High octave (`+12`) |
| **`F9`** (or **`1`/`2`/`3`**) | Emergency / Combat Stop | **Middle Mouse** → Sharp (`+1` semitone) |

### 🛡️ Safety & SmartScreen Notice
- Runs locally via Windows `SendInput` only — **never reads or modifies game memory**.
- Unsigned open-source `.exe` files may trigger Windows SmartScreen on first launch (*More info → Run anyway* only when downloaded from official **[Releases](https://github.com/huuhoa43/Delta-Force-Harmonica-Auto-Player/releases/latest)**).

---

<a id="tiếng-việt"></a>
## 🇻🇳 Tiếng Việt

<p align="center">
  <img src="docs/preview_vi.jpg" alt="Delta Force Harmonica v2.1 — Giao diện Tiếng Việt" width="820"/>
</p>

> **Tóm tắt nhanh những điều quan trọng**
> - **Siêu nhẹ, chạy ngay**: 1 file `.exe` duy nhất (**3.7 MB**, viết bằng **Rust**) — không cần cài Python, Rust hay VS Code.
> - **Tự xin quyền Admin & Tự tạo `config.json`**: Bấm đúp là chạy được trong *Delta Force*; nếu chưa có `config.json`, app tự tạo sẵn kèm 4 bài gốc (*Chuot Xin An*, *TAKEDISKRUSH*, *BÀI CA ĐAU KHỔ CỦA KẺ CÔ ĐƠN*, **Rush E**).
> - **Đầy đủ đồ chơi trong game**: **Mini HUD xuyên chuột** (kéo-thả vị trí, chỉnh độ mờ, chạy chữ, đếm ngược), **Nghe thử 0ms**, kéo-thả **`.mid`**, **Share Code gửi qua Discord (`DFH1:...`)**, và **Combat Panic Stop (`1`/`2`/`3`)**.

### ✨ Tính năng nổi bật bản v2.1
- **Giao diện Obsidian & Vàng đồng + Song ngữ VI/EN**: Màn hình chọn ngôn ngữ lần đầu (tự nhớ cho các lần sau), sóng âm Visualizer ánh vàng đồng và icon kèn Harmonica HD.
- **Mini HUD Overlay xuyên chuột**: Kéo-thả vị trí (`✋ Kéo chỉnh HUD` / `🔒 Khóa HUD`), chỉnh **Độ mờ**, chạy chữ **Marquee**, hiện **đếm ngược 3... 2... 1...** và đồng bộ tức thì `F6`/`F7`.
- **Nghe thử nhanh 0ms delay**: Bấm `🔊 Nghe thử` để nghe thẳng tiếng kèn Harmonica qua loa máy kiểm tra tốc độ & tông.
- **Nhập file `.mid` thông minh**: Kéo-thả file `.mid`/`.midi` — tự **Auto-Trim**, popup **Chọn Track**, **Arpeggio Mode (15ms)**, phát hiện bài trùng và **Dịch tông riêng (-12..+12)**.
- **Chia sẻ bài hát 1 dòng mã (`DFH1:...`)**: Bấm `📋 Copy` gửi qua Discord cho đồng đội, bên kia bấm `📥 Dán` là nhập bài trong 1 giây.
- **An toàn & Tiện ích**: **Combat Panic Stop (`1`/`2`/`3`)**, tự dừng khi `Alt+Tab`, **Chỉ bật phím tắt trong game Delta Force**, **Humanize (±10ms)**, **Thu gọn khay hệ thống**, **Ghi âm trực tiếp (`🔴 Ghi`)**, **Sửa nốt mini (`🎼`)**, **Ghim (`★`)**, **Tag**, **Shuffle / Auto-Next**, và **Tự báo cập nhật từ GitHub**.

### ⌨️ Phím tắt mặc định & Bản đồ phím kèn (38 bán âm)
| Phím | Chức năng | Ánh xạ phím kèn Harmonica |
| :--- | :--- | :--- |
| **`F8`** | Phát / Tạm dừng | Nốt **`1–8`** → phím **`Z, X, C, V, B, N, M, ,`** |
| **`F6` / `F7`** | Chuyển bài trước / sau | **Chuột trái** → Quãng thấp (`-12`) · **Chuột phải** → Quãng cao (`+12`) |
| **`F9`** (hoặc **`1`/`2`/`3`**) | Dừng khẩn cấp / Rút súng | **Chuột giữa** → Nốt thăng (`+1` bán âm) |

### 🛡️ Lưu ý an toàn & Windows SmartScreen
- Công cụ chỉ giả lập phím cục bộ qua `SendInput` — **không can thiệp bộ nhớ hay file game**.
- File `.exe` mã nguồn mở chưa mua chữ ký số thương mại có thể hiện bảng SmartScreen lần đầu mở (*More info → Run anyway* chỉ khi tải từ đúng trang **[Releases](https://github.com/huuhoa43/Delta-Force-Harmonica-Auto-Player/releases/latest)** chính thức).

---

**Created by [huuhoa43](https://github.com/huuhoa43)** · Licensed under the MIT License.
