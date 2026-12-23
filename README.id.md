<p align="center">
  <img src="assets/nmx-icon.svg" alt="Ikon Nusa Media Mux (NMX)" width="96" />
</p>

<p align="center">
  <a href="README.md">English</a> | <strong>Indonesia</strong>
</p>

# Nusa Media Mux (NMX)

**Nusa Media Mux** adalah aplikasi desktop untuk transcoding media, pengunduh YouTube, inspektor metadata EXIF/AI, serta pemisah vokal/instrumen karaoke yang dibangun menggunakan **Rust** dan **Slint**.

Dikembangkan oleh **PT. Meranti Corporation** · Dilisensikan di bawah **PolyForm Noncommercial 1.0.0**.

---

## Fitur

- **Transcoding Foto, Audio & Video** yang ditenagai oleh **FFmpeg** (dengan dukungan akselerasi perangkat keras NVIDIA NVENC, Intel QSV, AMD AMF, dan Apple VideoToolbox).
- **Unduhan YouTube & Pemilihan Kualitas** yang ditenagai oleh **YT-DLP** (mendukung cookie browser, `cookies.txt` kustom, penyimpanan thumbnail, serta ekstraksi MP4/WebM/Audio).
- **Pemisahan Stem Vokal/Instrumen & Karaoke** menggunakan `audio-separator` (MDX-Net / BS-Roformer / Demucs) dengan deteksi profil GPU/VRAM otomatis dan opsi muxing kanal Karaoke L/R (`Left = Instrumental`, `Right = Original`).
- **Inspektor Konten EXIF & AI** (`Show EXIF / Metadata Info`): menampilkan pengaturan kamera (Make, Model, Lens, ISO, Aperture, Shutter Speed, Focal Length), koordinat GPS dengan tautan Google Maps yang dapat diklik, nama aplikasi kamera/editor, serta deteksi pembuatan/penyuntingan AI (Stable Diffusion, ComfyUI, Midjourney, DALL-E, Adobe Firefly, Google SynthID/Imagen, C2PA, dll.).
- **Antarmuka Multi-Bahasa**: lokalisasi berbasis JSON (`lang/en.json`, `lang/id.json`) dengan deteksi bahasa OS otomatis.
- **Integrasi Server MCP (`--mcp`)**: mengekspos konversi media, probing/unduhan YouTube, dan kontrol antrean GUI langsung ke agen AI eksternal melalui JSON-RPC 2.0 stdio.

---

## Perbandingan

Perbandingan **Nusa Media Mux (NMX)** dengan alat media populer kategori Open Source, Freeware, dan Shareware / Berbayar:

### Open Source

| Fitur | Nusa Media Mux (NMX) | FormatFactory | HandBrake | FFmpeg (CLI) | Shutter Encoder | VERT.sh | YT-DLP (CLI) | Ultimate Vocal Remover (UVR5) |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **Lisensi / Tingkatan** | Open Source (PolyForm NC) | Open Source / Gratis | Open Source (GPLv2) | Open Source (LGPL/GPL) | Open Source (GPLv3) | Open Source (AGPLv3) | Open Source (Unlicense) | Open Source (MIT) |
| **Format Gambar** | ✅ (termasuk RAW, HEIC, WebP, HDR) | ✅ | ❌ | ✅ | ✅ | ✅ | ❌ | ❌ |
| **Format Audio** | ✅ (termasuk RAW/PCM/SAM) | ✅ | ❌ | ✅ | ✅ | ✅ | ❌ | ✅ (stem) |
| **Format Dokumen** | 🚧 Segera hadir | ✅ (PDF/Office) | ❌ | ❌ | ❌ | ✅ | ❌ | ❌ |
| **Format Video** | ✅ (termasuk MKV, MXF, DVD/MPG) | ✅ | ✅ | ✅ | ✅ | ✅ | ❌ | ❌ |
| **Pengunduh YouTube** | ✅ (GUI + Kualitas & Cookie) | ✅ (Dasar) | ❌ | ❌ | ✅ (via YT-DLP) | ❌ | ✅ (Khusus CLI) | ❌ |
| **Pemisahan Audio** | ✅ (MDX-Net, MDXC, Demucs, VR + Karaoke L/R) | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ✅ (Mandiri) |
| **Platform** | Desktop (Win dan Linux), macOS segera hadir | Desktop (Win) | Desktop (Win, macOS, Linux) | Desktop (CLI) | Desktop (Win, macOS, Linux) | Web (Self-host / Browser) | Desktop (CLI) | Desktop (Win, macOS, Linux) |
| **Antarmuka Ramah Pengguna** | ✅ GUI Native Modern | ✅ | ✅ | ❌ Khusus CLI | ✅ | ✅ Web UI | ❌ Khusus CLI | ✅ |

### Freeware

| Fitur | Nusa Media Mux (NMX) | XMedia Recode | Digital Media Converter |
| :--- | :---: | :---: | :---: |
| **Lisensi / Tingkatan** | Open Source (PolyForm NC) | Freeware | Freeware |
| **Format Gambar** | ✅ | ❌ | ❌ |
| **Format Audio** | ✅ | ✅ | ✅ |
| **Format Dokumen** | 🚧 Segera hadir | ❌ | ❌ |
| **Format Video** | ✅ | ✅ | ✅ |
| **Pengunduh YouTube** | ✅ | ❌ | ❌ |
| **Pemisahan Audio** | ✅ | ❌ | ❌ |
| **Platform** | Desktop (Win dan Linux), macOS segera hadir | Desktop (Win) | Desktop (Win) |
| **Antarmuka Ramah Pengguna** | ✅ GUI Native Modern | ⚠️ UI Padat / Lawas | ✅ |

### Shareware / Berbayar

| Fitur | Nusa Media Mux (NMX) | Wondershare UniConverter | WinX HD Video Converter | Xilisoft Video Converter | vocalremover.org |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **Lisensi / Tingkatan** | Open Source (PolyForm NC) | Berbayar / Langganan | Berbayar / Shareware | Berbayar / Shareware | Freemium / Berbayar (Online) |
| **Format Gambar** | ✅ | ✅ | ❌ | ❌ | ❌ |
| **Format Audio** | ✅ | ✅ | ✅ | ✅ | ✅ (khusus stem) |
| **Format Dokumen** | 🚧 Segera hadir | ❌ | ❌ | ❌ | ❌ |
| **Format Video** | ✅ | ✅ | ✅ | ✅ | ❌ |
| **Pengunduh YouTube** | ✅ | ✅ | ✅ | ❌ | ❌ |
| **Pemisahan Audio** | ✅ (GPU/CPU Lokal + Remote) | ✅ (AI Dasar) | ❌ | ❌ | ✅ (Cloud / Batas File) |
| **Platform** | Desktop (Win dan Linux), macOS segera hadir | Desktop (Win, macOS) | Desktop (Win, macOS) | Desktop (Win, macOS) | Web (Browser) |
| **Antarmuka Ramah Pengguna** | ✅ GUI Native Modern | ✅ | ✅ | ✅ | ✅ Web UI |

---

## Untuk Pengguna Akhir: Instalasi & Menjalankan Aplikasi

### 1. Unduh & Jalankan
Anda dapat menginstal atau menjalankan **Nusa Media Mux (NMX)** menggunakan paket installer OS atau arsip portabel `.zip`:
- **Paket Installer** *(tergantung sistem operasi yang digunakan)*:
  - **Windows**: installer `.exe`
  - **Linux**: `.deb` (Debian/Ubuntu), `.rpm` (Fedora/RHEL), `.pkg` / AppImage, dll.
  - **macOS**: disk image `.dmg`
- **Arsip Portabel (`.zip`)**:
  - Ekstrak arsip `.zip` ke folder mana pun pilihan Anda dan jalankan file executable secara langsung:
    - **Windows**: `NusaMediaMux.exe`
    - **Linux**: `NusaMediaMux` (biner ELF tanpa ekstensi file)

### 2. Alat Eksternal yang Diperlukan
Karena perbedaan lisensi perangkat lunak, alat eksternal seperti **FFmpeg** dan **YT-DLP** harus diinstal secara terpisah oleh pengguna.

Secara bawaan, **FFmpeg Source Mode** dan **YT-DLP Source Mode** pada **Settings -> Core Media Tools** disetel ke **`System`**:
- **Mode `System` (Bawaan)**:
  - Pastikan **FFmpeg** dan **YT-DLP** sudah terinstal secara sistem dan lokasi foldernya sudah didaftarkan di **Environment Variables (`PATH`)** sistem operasi Anda.
  - Saat mode `System` dipilih, Nusa Media Mux menjalankan perintah `ffmpeg` dan `yt-dlp` secara langsung tanpa perlu merujuk ke path folder tertentu.
  - **Menambahkan FFmpeg & YT-DLP ke Environment Variables (`PATH`) di Windows**:
    1. Buka **Settings -> System -> About -> Advanced system settings**.
    2. Pilih tab **Advanced** lalu klik **Environment Variables...**.
    3. Pada bagian **System variables**, pilih **`Path`** lalu klik **Edit**.
    4. Klik **New**, kemudian klik **Browse...** untuk memilih folder yang berisi `ffmpeg.exe` (misalnya, `C:\ffmpeg\bin`).
    5. Ulangi langkah 4 (**New -> Browse...**) untuk menambahkan folder yang berisi `yt-dlp.exe`.
    6. Klik **OK** pada semua dialog untuk menyimpan konfigurasi Environment Variables.
  - **Lokasi Biner Bawaan di Linux & macOS**:
    - **Linux**: Secara bawaan, biner `ffmpeg` dan `yt-dlp` disimpan di `/usr/bin` atau `/usr/local/bin`.
    - **macOS**: Secara bawaan, biner `ffmpeg` dan `yt-dlp` disimpan di `/usr/local/bin/` (Homebrew di Intel Mac atau build manual) atau `/opt/homebrew/bin/` (Homebrew di Apple Silicon).
- **Mode `External` (`External (Custom Path)`)**:
  - Pilih mode ini di **Settings -> Core Media Tools** apabila folder FFmpeg atau YT-DLP Anda **tidak** didaftarkan di `PATH`, lalu pilih file executable `ffmpeg` / `yt-dlp` secara manual.
  - Catatan: Jika **YT-DLP Source Mode** disetel ke **External** dan path dibiarkan kosong, tombol **Add from YouTube** akan dinonaktifkan sampai path dikonfigurasi.

#### Menginstal FFmpeg & YT-DLP melalui CLI
- **FFmpeg** (`ffmpeg.exe` di Windows, `ffmpeg` di macOS/Linux) — diperlukan untuk konversi Foto, Audio, Video, inspeksi waveform, dan penggabungan (merging) stream YouTube.
  - **Windows (PowerShell)**:
    ```powershell
    winget install Gyan.FFmpeg
    ```
  - **Linux (Debian / Ubuntu)**:
    ```bash
    sudo apt-get update && sudo apt-get install -y ffmpeg
    ```
    *(Untuk Fedora/RHEL gunakan `sudo dnf install ffmpeg`; untuk Arch Linux gunakan `sudo pacman -S ffmpeg`.)*
  - **macOS (Homebrew)**:
    ```bash
    brew install ffmpeg
    ```
  - Atau unduh build statis langsung dari [ffmpeg.org](https://ffmpeg.org/download.html).
- **YT-DLP** (`yt-dlp.exe` di Windows, `yt-dlp` di macOS/Linux) — diperlukan untuk fitur **Add from YouTube**.
  - **Windows (PowerShell)**:
    ```powershell
    winget install yt-dlp.yt-dlp
    ```
  - **Linux (Debian / Ubuntu)**:
    ```bash
    sudo apt-get install -y yt-dlp
    ```
    *(Atau instal melalui Python: `pip install yt-dlp`.)*
  - **macOS (Homebrew)**:
    ```bash
    brew install yt-dlp
    ```
  - Atau unduh dari [github.com/yt-dlp/yt-dlp/releases](https://github.com/yt-dlp/yt-dlp/releases).

#### Menginstal Zenity (Dialog File & Folder di Linux / UNIX / BSD)
Pada **Linux** (host asli, VM, maupun WSL2) dan **BSD**, Nusa Media Mux menggunakan **`zenity`** secara bawaan untuk dialog **Browse** file/folder (dengan fallback otomatis ke `kdialog`, `yad`, atau `python3` `tkinter`). Sebagian distro desktop sudah menyertakan `zenity`, namun instalasi minimal/server/VM/BSD mungkin perlu menginstalnya secara manual:
- **Turunan Debian / Ubuntu** (Ubuntu, Debian, Linux Mint, Pop!_OS, Kali, dll.):
  ```bash
  sudo apt update && sudo apt install -y zenity
  ```
- **Turunan RHEL** (Fedora, RHEL, AlmaLinux, Rocky Linux, CentOS Stream):
  ```bash
  sudo dnf install -y zenity
  # Atau pada RHEL/CentOS versi lama:
  sudo yum install -y zenity
  ```
- **Distro Linux lainnya**:
  - **Arch Linux / Manjaro / EndeavourOS**: `sudo pacman -S zenity`
  - **openSUSE**: `sudo zypper install zenity`
  - **Alpine Linux**: `sudo apk add zenity`
  - **Void Linux**: `sudo xbps-install -S zenity`
  - **Gentoo**: `sudo emerge gnome-extra/zenity`
  - **NixOS**: `nix-env -iA nixpkgs.zenity` *(atau tambahkan `pkgs.zenity` ke `environment.systemPackages`)*
- **UNIX / Turunan BSD**:
  - **FreeBSD / DragonFly BSD**: `sudo pkg install zenity`
  - **OpenBSD**: `doas pkg_add zenity`
  - **NetBSD**: `sudo pkgin install zenity`

*(Fallback opsional jika tidak memakai `zenity`: instal `kdialog` untuk KDE, `yad`, atau `python3-tk` untuk dialog Tkinter. Untuk fitur **Paste** clipboard di Linux/BSD, instal `wl-clipboard` di Wayland atau `xclip`/`xsel` di X11.)*

### 3. Opsional: Pemisahan Audio (Karaoke / Stem Separation)
Nusa Media Mux mendukung dua mode **Audio Separation Machine** di **Settings -> Vocal Remover / Stem Separation Engine**:

#### Opsi A: Local (Jalankan di Perangkat Ini)
Pemisahan lokal memerlukan **Python 3.12** (3.10–3.12), **`audio-separator`**, serta GPU yang didukung (disarankan) atau fallback CPU.

> **Mengapa `uv` disarankan:** `audio-separator` bergantung pada paket seperti `diffq-fixed` yang gagal di-build dari source pada Python 3.13/3.14 (misalnya error Cython `bitpack.pyx`). Menggunakan **`uv`** memungkinkan Anda menginstal **Python 3.12** (`python.exe`) terisolasi dan environment `.venv-sep` dalam hitungan detik tanpa mengubah Python sistem Anda.

1. **Instal `uv` & Python 3.12 (Disarankan)**:
   - **Windows (PowerShell)**:
     ```powershell
     winget install --id=astral-sh.uv -e
     # Atau melalui skrip installer resmi:
     powershell -ExecutionPolicy ByPass -c "irm https://astral.sh/uv/install.ps1 | iex"

     uv python install 3.12
     ```
     *(Sebagai alternatif, instal Python 3.12 langsung dengan `winget install Python.Python.3.12`.)*
   - **Linux (Debian / Ubuntu / Fedora / Arch)**:
     ```bash
     curl -LsSf https://astral.sh/uv/install.sh | sh
     uv python install 3.12
     ```
   - **macOS (Homebrew atau installer `uv`)**:
     ```bash
     brew install uv
     uv python install 3.12
     ```
     *(Jika Anda membutuhkan path langsung ke biner `python.exe` / `python3` yang dikelola `uv`, jalankan `uv python find 3.12`.)*

2. **GPU yang Didukung & Persyaratan CUDA**:
   - **GPU NVIDIA** (memerlukan [NVIDIA CUDA Toolkit](https://developer.nvidia.com/cuda-downloads) + cuDNN yang sesuai dengan arsitektur GPU Anda):
     - **CUDA 11.8** (`cu118`): Maxwell (seri GTX 900 / MX) & Pascal (seri GTX 10)
     - **CUDA 12.6** (`cu126`): Turing / Ampere / Ada Lovelace (GTX 1650, seri RTX 20 / 30 / 40)
     - **CUDA 12.8+** (`cu128`): Blackwell (seri RTX 50) & NVIDIA ARM64
   - **AMD / Intel / Apple / ARM**:
     - **Windows**: DirectML untuk AMD Radeon RX / RDNA APU modern, Intel Arc, dan Qualcomm Adreno (Windows on ARM).
     - **Linux**: ROCm 6.2 untuk GPU AMD modern; Intel XPU untuk Intel Arc.
     - **macOS**: Apple Silicon (M1/M2/M3/M4) melalui Metal MPS.
   - **Fallback CPU**: Didukung otomatis jika tidak ada GPU kompatibel yang terdeteksi (lebih lambat dibandingkan GPU).

3. **Buat `.venv-sep` & Instal `audio-separator` menggunakan `uv`**:
   - **Windows (PowerShell)**:
     ```powershell
     uv venv .venv-sep --python 3.12
     uv pip install --python .\.venv-sep\Scripts\python.exe "audio-separator[gpu]"
     ```
     *(Gunakan `"audio-separator[cpu]"` jika Anda tidak memiliki GPU NVIDIA CUDA yang didukung. Jika lebih memilih Python standar alih-alih `uv`, jalankan `py -3.12 -m venv .venv-sep` diikuti `.\.venv-sep\Scripts\pip install "audio-separator[gpu]"`.)*
   - **Linux / macOS**:
     ```bash
     uv venv .venv-sep --python 3.12
     uv pip install --python ./.venv-sep/bin/python "audio-separator[gpu]"
     ```
     *(Gunakan `"audio-separator[cpu]"` untuk konfigurasi khusus CPU.)*

4. Buka **Settings -> Vocal Remover / Stem Separation Engine**, centang **Enable Vocal Remover**, pilih **Audio Separation Machine: Local**, lalu atur **Audio Separator Path** ke `.venv-sep\Scripts\audio-separator.exe` (Windows) atau `.venv-sep/bin/audio-separator` (Linux/macOS).

#### Opsi B: Remote (Nusa Media Server)
Pemisahan remote mengalihkan pemrosesan stem vokal/instrumen ke **Nusa Media Server** self-hosted (memerlukan lisensi) atau penyedia layanan hosting GPU server pihak ketiga berlisensi:
1. Buka **Settings -> Vocal Remover / Stem Separation Engine**, centang **Enable Vocal Remover**, lalu pilih **Audio Separation Machine: Remote**.
2. Masukkan detail server yang diberikan oleh administrator server Anda:
   - **Host**: Nama domain atau alamat IP Nusa Media Server (misalnya `example.com` atau `192.168.1.50`). Tanyakan kepada Administrator untuk host server.
   - **Port**: Nomor port server (misalnya `8000`). Tanyakan kepada Administrator untuk port server.
   - **Token**: Token akses untuk autentikasi (setiap token dapat dibatasi cakupan atau batas pemakaiannya oleh administrator server).

*Catatan: Fitur pemisahan audio melalui GPU server remote saat ini sedang dalam tahap segera hadir (coming soon).*

### 4. Folder Konfigurasi
Pengaturan disimpan di:
- **Windows**: `%APPDATA%\NusaMediaMux\settings.ini`
- **macOS**: `~/Library/Application Support/NusaMediaMux/settings.ini`
- **Linux**: `~/.config/NusaMediaMux/settings.ini`

Anda dapat membuka folder ini kapan saja melalui menu **File -> Show Configuration Folder**.

### 5. Menjalankan sebagai Server MCP (Opsional)
1. Aktifkan **Enable MCP Server** di **Settings -> MCP Server** (atau melalui menu klik kanan ikon system tray).
2. Arahkan konfigurasi klien MCP Anda ke:
   ```json
   {
     "command": "NusaMediaMux.exe",
     "args": ["--mcp"]
   }
   ```
   Biarkan GUI Nusa Media Mux tetap berjalan jika Anda ingin alat MCP `gui_*` menambahkan antrean dan memulai pekerjaan langsung di jendela aplikasi.

---

## Untuk Kontributor: Build dari Source

### Prasyarat
- **Toolchain Rust** (1.85+ / Edition 2024): instal melalui [rustup.rs](https://rustup.rs/).
- **Windows (target GNU)** *(jika melakukan build dengan `x86_64-pc-windows-gnu` seperti pada `Cargo.toml`)*: `w64devkit` / MinGW-w64 GCC, atau gunakan toolchain MSVC standar (`x86_64-pc-windows-msvc`).
- **Linux**: compiler C++, `pkg-config`, dan library pengembangan Slint/X11/Wayland (`libfontconfig1-dev`, `libxkbcommon-dev`, dll.).

### Build & Jalankan
```bash
# Clone repositori
git clone https://github.com/MerantiCorp/Nusa-Media-Mux-Desktop.git
cd nusa-media-mux

# Jalankan dalam mode debug
cargo run

# Jalankan unit test
cargo test

# Build biner rilis yang teroptimasi
cargo build --release
```
File executable hasil kompilasi akan berada di `target/release/NusaMediaMux.exe` (atau `target/release/NusaMediaMux` di Linux/macOS).

### Struktur Proyek
```text
├── assets/                    # Aset seperti gambar, ikon, dll.
│   ├── nmx-icon.ico           # Ikon aplikasi untuk file biner / executable
│   ├── nmx-icon.svg           # Kode sumber ikon aplikasi
│   ├── nmx.rc                 # Skrip resource Windows untuk menyematkan ikon aplikasi dan metadata executable
├── Cargo.toml                 # Konfigurasi paket & optimasi rilis
├── build.rs                   # Entrypoint compiler UI Slint (ui/appwindow.slint)
├── lang/
│   ├── en.json                # String UI bahasa Inggris (fallback bawaan)
│   └── id.json                # String UI bahasa Indonesia
├── ui/                        # File UI deklaratif Slint
│   ├── appwindow.slint        # Jendela utama, menu bar, tabel antrean, summary/tab, modal
│   ├── settings.slint         # Panel pengaturan
│   ├── output.slint           # Komponen bersama OutputEncodingConfig, DarkCheckBox, AudioWavePanel
│   ├── output_photo.slint     # Jendela konfigurasi output foto
│   ├── output_audio.slint     # Jendela konfigurasi output audio
│   ├── output_video.slint     # Jendela konfigurasi output video
│   ├── output_youtube.slint   # Jendela konfigurasi unduhan YouTube
│   ├── exif.slint             # Jendela inspektor EXIF, GPS & deteksi AI
│   ├── logviewer.slint        # Jendela penampil log real-time
│   ├── about.slint            # Dialog Tentang (About)
│   ├── config.slint           # Global Slint AppInfo
│   └── lang.slint             # Global Slint Lang
└── src/                       # Modul backend Rust
    ├── main.rs                # Entrypoint, bridge IPC, penghubung callback UI
    ├── config.rs              # Konstanta nama aplikasi, versi, pengembang, lisensi
    ├── settings.rs            # Persistensi settings.ini, resolusi alat, pemilih file native
    ├── i18n.rs                # Pemuat lokalisasi JSON & binding Lang Slint
    ├── queue.rs               # QueueEntry, AppState, penanganan bentrok tujuan & sinkronisasi UI
    ├── render.rs              # Worker encode/unduh berurutan & pelaksana proses
    ├── audio_separation.rs    # Demuxing, eksekusi audio-separator, muxing Karaoke L/R
    ├── hardware_profile.rs    # Deteksi GPU/VRAM/CPU & rekomendasi pemisahan audio
    ├── windows.rs             # Peluncur jendela sekunder & dialog kesiapan alat
    ├── output.rs              # Pemeriksaan FFmpeg/YT-DLP, deteksi akselerasi HW, analisis gelombang L/R
    ├── output_photo.rs        # Penyusun argumen FFmpeg untuk foto
    ├── output_audio.rs        # Penyusun argumen FFmpeg untuk audio
    ├── output_video.rs        # Kompatibilitas codec video & penyusun argumen FFmpeg
    ├── output_youtube.rs      # Probing YT-DLP & penyusun argumen unduhan
    ├── exif.rs                # Parser EXIF/XMP/PNG, URL Google Maps, detektor tanda tangan AI
    ├── logviewer.rs           # Buffer log thread-safe & konsol debug Windows
    ├── mcp.rs                 # Server MCP JSON-RPC 2.0 stdio & klien IPC GUI
    └── systray.rs             # Ikon & menu system tray Windows
```

### Menambahkan Bahasa Baru
1. Salin `lang/en.json` menjadi `lang/<kode_negara>.json` (misalnya `lang/ja.json`) lalu terjemahkan nilai string-nya.
2. Daftarkan opsi bahasa baru tersebut di `src/i18n.rs` dan `ui/settings.slint`.
3. Jalankan `cargo test` untuk memverifikasi parsing JSON dan resolusi kunci bahasa.

---

## Pengakuan AI (AI Acknowledgement)

Kode ini ditulis dengan bantuan AI **Google Antigravity**. Tim pengembang telah melakukan peninjauan dan pengujian secara manual untuk memastikan aplikasi dapat berjalan dengan benar.
