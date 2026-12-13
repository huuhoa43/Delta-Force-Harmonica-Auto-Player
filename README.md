# 🎵 Delta Force Harmonica Auto Player v2.1

<p align="center">
  <a href="https://github.com/huuhoa43/Delta-Force-Harmonica-Auto-Player/releases/latest">
    <img src="https://img.shields.io/github/v/release/huuhoa43/Delta-Force-Harmonica-Auto-Player?style=for-the-badge&label=Latest%20Release&color=E8AE68" alt="Latest Release"/>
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

**Delta Force Harmonica Auto Player v2.1** is an ultra-lightweight (~3.7 MB), zero-dependency Windows desktop app built in **Rust** to automatically play harmonica melodies in *Delta Force* with studio-grade timing accuracy.

### ✨ What's New in v2.1
- **Obsidian & Burnished Gold UI**: Inspired directly by *Delta Force*'s ornate harmonica, with a real-time gold audio visualizer and bilingual **English / Vietnamese** support (remembers your choice).
- **Click-Through Mini HUD Overlay**: Draggable in-game HUD with adjustable **Opacity**, smooth **Marquee** title scrolling, `3... 2... 1...` **Countdown**, and instant `F6`/`F7` song sync.
- **0ms Harmonica Audio Preview**: Test any song or imported `.mid` directly through your speakers using Windows' built-in Harmonica MIDI synth before entering a match.
- **Smart MIDI Importer**: Drag & drop `.mid`/`.midi` files — features **Auto-Trim**, **Multi-Track Selector**, **Arpeggio Mode (15ms)**, **Duplicate Detection**, and per-song **Transpose (-12 to +12)**.
- **Discord Share Codes (`DFH1:...`)**: Copy a single-line song code and send it to your squad — paste to import in 1 second.
- **Combat-Ready Safety**: **Combat Panic Stop** (instantly stops on weapon swap keys `1`/`2`/`3`), **Auto-stop on Alt+Tab**, **Only-in-Game Hotkeys**, **Humanize (±10ms)**, and **System Tray** minimize.
- **Built-in Tools**: **Live Recorder** (record your own playing), **Quick Note Editor**, **Favorites (`★`)**, **Tags** (`Meme` / `Anime` / `Nhạc Việt` / `Chill`), **Shuffle & Auto-Next**, **Play Counter**, and **GitHub Auto-Updater**.
- **Built-in Songs**: Includes *Chuot Xin An*, *TAKEDISKRUSH*, *BÀI CA ĐAU KHỔ CỦA KẺ CÔ ĐƠN*, and **Rush E**!

### 🚀 Quick Start
1. Download `DeltaForceHarmonica_v2.1.exe` from **[GitHub Releases](https://github.com/huuhoa43/Delta-Force-Harmonica-Auto-Player/releases/latest)**.
2. Double-click to run (automatically requests **Administrator** privileges so *Delta Force* accepts `SendInput`).
3. If `config.json` is missing, the app automatically generates one with all default songs.
4. Default hotkeys (customizable in `⚙`):
   - `F8`: Play / Pause
   - `F6` / `F7`: Previous / Next song
   - `F9` (or `1`/`2`/`3` in combat): Emergency Stop

---

<a id="tiếng-việt"></a>
## 🇻🇳 Tiếng Việt

**Delta Force Harmonica Auto Player v2.1** được viết lại hoàn toàn bằng **Rust + egui** — siêu nhẹ (~3.7 MB), **tải về chạy ngay không cần cài Python hay Rust**, giao diện **Obsidian & Burnished Gold** lấy cảm hứng từ chính chiếc kèn trong game *Delta Force*.

### ✨ Tính năng nổi bật ở bản v2.1
- **Giao diện Obsidian & Vàng đồng + Song ngữ VI/EN**: Màn hình chọn ngôn ngữ ở lần mở đầu tiên (tự nhớ cho các lần sau), có sóng âm thanh Visualizer ánh vàng đồng và icon kèn Harmonica HD.
- **Mini HUD Overlay xuyên chuột**: Kéo-thả tự do vị trí HUD (`✋ Kéo chỉnh HUD` / `🔒 Khóa HUD`), chỉnh **Độ mờ (Opacity)**, chạy chữ **Marquee**, hiện **đếm ngược 3... 2... 1...** và đồng bộ tức thì `F6`/`F7`.
- **Nghe thử nhanh 0ms delay**: Bấm `🔊 Nghe thử` để nghe thẳng tiếng kèn Harmonica qua loa máy kiểm tra tốc độ & tông trước khi vào trận.
- **Nhập file `.mid` thông minh**: Kéo-thả file `.mid`/`.midi` vào cửa sổ — tự **Auto-Trim** khoảng lặng đầu/cuối, popup **Chọn Track** nhạc cụ, **Arpeggio Mode** rải hợp âm 15ms, phát hiện bài trùng và **Dịch tông riêng (-12..+12)** cho từng bài.
- **Chia sẻ bài hát 1 dòng mã (`DFH1:...`)**: Bấm `📋 Copy` gửi qua Discord cho đồng đội, bên kia bấm `📥 Dán` là có ngay bài hát trong 1 giây.
- **An toàn khi chiến đấu**: **Combat Panic Stop** (chạm phím đổi súng `1`/`2`/`3` dừng kèn ngay), tự dừng khi `Alt+Tab`, **Chỉ bật phím tắt trong game Delta Force**, **Humanize (±10ms)** và thu gọn xuống **khay hệ thống (System Tray)**.
- **Công cụ tiện ích**: **Ghi âm trực tiếp (`🔴 Ghi`)**, **Trình sửa nốt mini (`🎼 Sửa nốt`)**, **Ghim yêu thích (`★`)**, phân loại **Tag**, **Shuffle / Auto-Next**, **Xóa bài có Hoàn tác 2s**, và **Tự báo cập nhật từ GitHub**.
- **Nhạc tích hợp sẵn**: *Chuot Xin An*, *TAKEDISKRUSH*, *BÀI CA ĐAU KHỔ CỦA KẺ CÔ ĐƠN*, và **Rush E**!

### 🚀 Cách sử dụng nhanh
1. Tải `DeltaForceHarmonica_v2.1.exe` tại trang **[GitHub Releases](https://github.com/huuhoa43/Delta-Force-Harmonica-Auto-Player/releases/latest)**.
2. Bấm đúp chạy (tự động xin quyền **Administrator** để game *Delta Force* nhận phím).
3. Chưa có `config.json`? App tự tạo sẵn file mặc định kèm đầy đủ bài hát ngay cạnh file `.exe`.
4. Phím tắt mặc định (đổi được trong nút `⚙`):
   - `F8`: Phát / Tạm dừng
   - `F6` / `F7`: Chuyển bài trước / bài sau
   - `F9` (hoặc `1`/`2`/`3` khi gặp địch): Dừng khẩn cấp

---

**Created by [huuhoa43](https://github.com/huuhoa43)** · Licensed under the MIT License.
