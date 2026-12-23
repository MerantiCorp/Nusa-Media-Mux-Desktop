<p align="center">
  <img src="assets/nmx-icon.svg" alt="Nusa Media Mux (NMX) Icon" width="96" />
</p>

<p align="center">
  <strong>English</strong> | <a href="README.id.md">Indonesia</a>
</p>

# Nusa Media Mux (NMX)

**Nusa Media Mux** is a desktop media transcoder, YouTube downloader, EXIF/AI metadata inspector, and karaoke vocal/instrument stem separator built with **Rust** and **Slint**.

Developed by **PT. Meranti Corporation** · Licensed under **PolyForm Noncommercial 1.0.0**.

---

## Features

- **Photo, Audio & Video Transcoding** powered by **FFmpeg** (with NVIDIA NVENC, Intel QSV, AMD AMF, and Apple VideoToolbox hardware acceleration support).
- **YouTube Download & Quality Selection** powered by **YT-DLP** (supports browser cookies, custom `cookies.txt`, thumbnail saving, and MP4/WebM/Audio extraction).
- **Karaoke & Vocal/Instrument Stem Separation** using `audio-separator` (MDX-Net / BS-Roformer / Demucs) with automatic GPU/VRAM hardware profiling and optional L/R Karaoke channel muxing (`Left = Instrumental`, `Right = Original`).
- **EXIF & AI Content Inspector** (`Show EXIF / Metadata Info`): displays camera settings (Make, Model, Lens, ISO, Aperture, Shutter Speed, Focal Length), GPS coordinates with clickable Google Maps link, camera/editor application name, and AI-generation/editing detection (Stable Diffusion, ComfyUI, Midjourney, DALL-E, Adobe Firefly, Google SynthID/Imagen, C2PA, etc.).
- **Multi-Language UI**: JSON-driven localization (`lang/en.json`, `lang/id.json`) with automatic OS language detection.
- **MCP Server Integration (`--mcp`)**: exposes media conversion, YouTube probing/downloading, and live GUI queue control to external AI agents over JSON-RPC 2.0 stdio.

---

## Comparison

How **Nusa Media Mux (NMX)** compares with popular Open Source, Freeware, and Shareware / Paid media tools:

### Open Source

| Feature | Nusa Media Mux (NMX) | FormatFactory | HandBrake | FFmpeg (CLI) | Shutter Encoder | VERT.sh | YT-DLP (CLI) | Ultimate Vocal Remover (UVR5) |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **License / Tier** | Open Source (PolyForm NC) | Open Source / Free | Open Source (GPLv2) | Open Source (LGPL/GPL) | Open Source (GPLv3) | Open Source (AGPLv3) | Open Source (Unlicense) | Open Source (MIT) |
| **Image Formats** | ✅ (incl. RAW, HEIC, WebP, HDR) | ✅ | ❌ | ✅ | ✅ | ✅ | ❌ | ❌ |
| **Audio Formats** | ✅ (incl. RAW/PCM/SAM) | ✅ | ❌ | ✅ | ✅ | ✅ | ❌ | ✅ (stems) |
| **Document Formats** | 🚧 Coming soon | ✅ (PDF/Office) | ❌ | ❌ | ❌ | ✅ | ❌ | ❌ |
| **Video Formats** | ✅ (incl. MKV, MXF, DVD/MPG) | ✅ | ✅ | ✅ | ✅ | ✅ | ❌ | ❌ |
| **YouTube Downloader** | ✅ (GUI + Quality & Cookies) | ✅ (Basic) | ❌ | ❌ | ✅ (via YT-DLP) | ❌ | ✅ (CLI only) | ❌ |
| **Audio Separation** | ✅ (MDX-Net, MDXC, Demucs, VR + Karaoke L/R) | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ✅ (Standalone) |
| **Platform** | Desktop (Win and Linux), macOS coming soon | Desktop (Win) | Desktop (Win, macOS, Linux) | Desktop (CLI) | Desktop (Win, macOS, Linux) | Web (Self-host / Browser) | Desktop (CLI) | Desktop (Win, macOS, Linux) |
| **Friendly User Interface** | ✅ Modern Native GUI | ✅ | ✅ | ❌ CLI Only | ✅ | ✅ Web UI | ❌ CLI Only | ✅ |

### Freeware

| Feature | Nusa Media Mux (NMX) | XMedia Recode | Digital Media Converter |
| :--- | :---: | :---: | :---: |
| **License / Tier** | Open Source (PolyForm NC) | Freeware | Freeware |
| **Image Formats** | ✅ | ❌ | ❌ |
| **Audio Formats** | ✅ | ✅ | ✅ |
| **Document Formats** | 🚧 Coming soon | ❌ | ❌ |
| **Video Formats** | ✅ | ✅ | ✅ |
| **YouTube Downloader** | ✅ | ❌ | ❌ |
| **Audio Separation** | ✅ | ❌ | ❌ |
| **Platform** | Desktop (Win and Linux), macOS coming soon | Desktop (Win) | Desktop (Win) |
| **Friendly User Interface** | ✅ Modern Native GUI | ⚠️ Dense / Legacy UI | ✅ |

### Shareware / Paid

| Feature | Nusa Media Mux (NMX) | Wondershare UniConverter | WinX HD Video Converter | Xilisoft Video Converter | vocalremover.org |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **License / Tier** | Open Source (PolyForm NC) | Paid / Subscription | Paid / Shareware | Paid / Shareware | Freemium / Paid (Online) |
| **Image Formats** | ✅ | ✅ | ❌ | ❌ | ❌ |
| **Audio Formats** | ✅ | ✅ | ✅ | ✅ | ✅ (stems only) |
| **Document Formats** | 🚧 Coming soon | ❌ | ❌ | ❌ | ❌ |
| **Video Formats** | ✅ | ✅ | ✅ | ✅ | ❌ |
| **YouTube Downloader** | ✅ | ✅ | ✅ | ❌ | ❌ |
| **Audio Separation** | ✅ (Local GPU/CPU + Remote) | ✅ (Basic AI) | ❌ | ❌ | ✅ (Cloud / File Limits) |
| **Platform** | Desktop (Win and Linux), macOS coming soon | Desktop (Win, macOS) | Desktop (Win, macOS) | Desktop (Win, macOS) | Web (Browser) |
| **Friendly User Interface** | ✅ Modern Native GUI | ✅ | ✅ | ✅ | ✅ Web UI |

---

## For End Users: Installation & Running

### 1. Download & Launch
You can install or run **Nusa Media Mux (NMX)** using either an OS installer package or a portable `.zip` archive:
- **Installer Package** *(depends on your operating system)*:
  - **Windows**: `.exe` installer
  - **Linux**: `.deb` (Debian/Ubuntu), `.rpm` (Fedora/RHEL), `.pkg` / AppImage, etc.
  - **macOS**: `.dmg` disk image
- **Portable Archive (`.zip`)**:
  - Extract the `.zip` archive to any folder of your choice and run the executable directly:
    - **Windows**: `NusaMediaMux.exe`
    - **Linux**: `NusaMediaMux` (ELF binary without file extension)

### 2. Required External Tools
Due to differences in software licenses, external tools such as **FFmpeg** and **YT-DLP** must be installed separately by the user.

By default, both **FFmpeg Source Mode** and **YT-DLP Source Mode** in **Settings -> Core Media Tools** are set to **`System`**:
- **`System` Mode (Default)**:
  - Ensure **FFmpeg** and **YT-DLP** are installed system-wide and their folder paths are registered in your OS **Environment Variables (`PATH`)**.
  - When `System` mode is selected, Nusa Media Mux runs `ffmpeg` and `yt-dlp` commands directly without pointing to a specific folder path.
  - **Adding FFmpeg & YT-DLP to Environment Variables (`PATH`) on Windows**:
    1. Open **Settings -> System -> About -> Advanced system settings**.
    2. Select the **Advanced** tab and click **Environment Variables...**.
    3. Under **System variables**, select **`Path`** and click **Edit**.
    4. Click **New**, then click **Browse...** to select the folder containing `ffmpeg.exe` (e.g., `C:\ffmpeg\bin`).
    5. Repeat step 4 (**New -> Browse...**) to add the folder containing `yt-dlp.exe`.
    6. Click **OK** on all dialogs to save your Environment Variables configuration.
  - **Default Binary Locations on Linux & macOS**:
    - **Linux**: By default, `ffmpeg` and `yt-dlp` binaries are installed in `/usr/bin` or `/usr/local/bin`.
    - **macOS**: By default, `ffmpeg` and `yt-dlp` binaries are installed in `/usr/local/bin/` (Homebrew on Intel Mac or manual builds) or `/opt/homebrew/bin/` (Homebrew on Apple Silicon).
- **`External` Mode (`External (Custom Path)`)**:
  - Select this mode in **Settings -> Core Media Tools** if your FFmpeg or YT-DLP folders are **not** registered in `PATH`, and manually browse to the `ffmpeg` / `yt-dlp` executable files.
  - Note: If **YT-DLP Source Mode** is set to **External** and the path is left empty, the **Add from YouTube** buttons are disabled until a path is configured.

#### Installing FFmpeg & YT-DLP via CLI
- **FFmpeg** (`ffmpeg.exe` on Windows, `ffmpeg` on macOS/Linux) — required for Photo, Audio, Video conversion, waveform inspection, and merging YouTube streams.
  - **Windows (PowerShell)**:
    ```powershell
    winget install Gyan.FFmpeg
    ```
  - **Linux (Debian / Ubuntu)**:
    ```bash
    sudo apt-get update && sudo apt-get install -y ffmpeg
    ```
    *(For Fedora/RHEL use `sudo dnf install ffmpeg`; for Arch Linux use `sudo pacman -S ffmpeg`.)*
  - **macOS (Homebrew)**:
    ```bash
    brew install ffmpeg
    ```
  - Or download static builds directly from [ffmpeg.org](https://ffmpeg.org/download.html).
- **YT-DLP** (`yt-dlp.exe` on Windows, `yt-dlp` on macOS/Linux) — required for **Add from YouTube**.
  - **Windows (PowerShell)**:
    ```powershell
    winget install yt-dlp.yt-dlp
    ```
  - **Linux (Debian / Ubuntu)**:
    ```bash
    sudo apt-get install -y yt-dlp
    ```
    *(Or install via Python: `pip install yt-dlp`.)*
  - **macOS (Homebrew)**:
    ```bash
    brew install yt-dlp
    ```
  - Or download from [github.com/yt-dlp/yt-dlp/releases](https://github.com/yt-dlp/yt-dlp/releases).

#### Installing Zenity (File & Folder Dialogs on Linux / UNIX / BSD)
On **Linux** (native host, VM, or WSL2) and **BSD**, Nusa Media Mux uses **`zenity`** by default for native **Browse** file/folder dialogs (with automatic fallback to `kdialog`, `yad`, or `python3` `tkinter`). While many desktop environments already include `zenity`, minimal/server/VM/BSD systems may need to install it manually:
- **Debian / Ubuntu derivatives** (Ubuntu, Debian, Linux Mint, Pop!_OS, Kali, etc.):
  ```bash
  sudo apt update && sudo apt install -y zenity
  ```
- **RHEL derivatives** (Fedora, RHEL, AlmaLinux, Rocky Linux, CentOS Stream):
  ```bash
  sudo dnf install -y zenity
  # Or on older RHEL/CentOS versions:
  sudo yum install -y zenity
  ```
- **Other Linux distributions**:
  - **Arch Linux / Manjaro / EndeavourOS**: `sudo pacman -S zenity`
  - **openSUSE**: `sudo zypper install zenity`
  - **Alpine Linux**: `sudo apk add zenity`
  - **Void Linux**: `sudo xbps-install -S zenity`
  - **Gentoo**: `sudo emerge gnome-extra/zenity`
  - **NixOS**: `nix-env -iA nixpkgs.zenity` *(or add `pkgs.zenity` to `environment.systemPackages`)*
- **UNIX / BSD derivatives**:
  - **FreeBSD / DragonFly BSD**: `sudo pkg install zenity`
  - **OpenBSD**: `doas pkg_add zenity`
  - **NetBSD**: `sudo pkgin install zenity`

*(Optional fallbacks if you do not use `zenity`: install `kdialog` for KDE, `yad`, or `python3-tk` for Tkinter file dialogs. For clipboard **Paste** on Linux/BSD, install `wl-clipboard` on Wayland or `xclip`/`xsel` on X11.)*

### 3. Optional: Audio Separation (Karaoke / Stem Separation)
Nusa Media Mux supports two **Audio Separation Machine** modes in **Settings -> Vocal Remover / Stem Separation Engine**:

#### Option A: Local (Run on This Machine)
Local separation requires **Python 3.12** (3.10–3.12), **`audio-separator`**, and a supported GPU (recommended) or CPU fallback.

> **Why `uv` is recommended:** `audio-separator` depends on packages such as `diffq-fixed` whose source builds fail on Python 3.13/3.14 (e.g., `bitpack.pyx` Cython errors). Using **`uv`** lets you install an isolated **Python 3.12** (`python.exe`) and `.venv-sep` environment in seconds without changing your system Python.

1. **Install `uv` & Python 3.12 (Recommended)**:
   - **Windows (PowerShell)**:
     ```powershell
     winget install --id=astral-sh.uv -e
     # Or via official installer script:
     powershell -ExecutionPolicy ByPass -c "irm https://astral.sh/uv/install.ps1 | iex"

     uv python install 3.12
     ```
     *(Alternatively, install Python 3.12 directly with `winget install Python.Python.3.12`.)*
   - **Linux (Debian / Ubuntu / Fedora / Arch)**:
     ```bash
     curl -LsSf https://astral.sh/uv/install.sh | sh
     uv python install 3.12
     ```
   - **macOS (Homebrew or `uv` installer)**:
     ```bash
     brew install uv
     uv python install 3.12
     ```
     *(If you need the path to the `uv`-managed `python.exe` / `python3` binary directly, run `uv python find 3.12`.)*

2. **Supported GPU & CUDA Requirements**:
   - **NVIDIA GPUs** (requires [NVIDIA CUDA Toolkit](https://developer.nvidia.com/cuda-downloads) + cuDNN matching your GPU architecture):
     - **CUDA 11.8** (`cu118`): Maxwell (GTX 900 / MX series) & Pascal (GTX 10 series)
     - **CUDA 12.6** (`cu126`): Turing / Ampere / Ada Lovelace (GTX 1650, RTX 20 / 30 / 40 series)
     - **CUDA 12.8+** (`cu128`): Blackwell (RTX 50 series) & NVIDIA ARM64
   - **AMD / Intel / Apple / ARM**:
     - **Windows**: DirectML for modern AMD Radeon RX / RDNA APUs, Intel Arc, and Qualcomm Adreno (Windows on ARM).
     - **Linux**: ROCm 6.2 for modern AMD GPUs; Intel XPU for Intel Arc.
     - **macOS**: Apple Silicon (M1/M2/M3/M4) via Metal MPS.
   - **CPU Fallback**: Supported automatically if no compatible GPU is detected (slower than GPU).

3. **Create `.venv-sep` & Install `audio-separator` using `uv`**:
   - **Windows (PowerShell)**:
     ```powershell
     uv venv .venv-sep --python 3.12
     uv pip install --python .\.venv-sep\Scripts\python.exe "audio-separator[gpu]"
     ```
     *(Use `"audio-separator[cpu]"` if you do not have a supported NVIDIA CUDA GPU. If you prefer standard Python instead of `uv`, run `py -3.12 -m venv .venv-sep` followed by `.\.venv-sep\Scripts\pip install "audio-separator[gpu]"`.)*
   - **Linux / macOS**:
     ```bash
     uv venv .venv-sep --python 3.12
     uv pip install --python ./.venv-sep/bin/python "audio-separator[gpu]"
     ```
     *(Use `"audio-separator[cpu]"` for CPU-only setups.)*

4. Open **Settings -> Vocal Remover / Stem Separation Engine**, check **Enable Vocal Remover**, select **Audio Separation Machine: Local**, and set **Audio Separator Path** to `.venv-sep\Scripts\audio-separator.exe` (Windows) or `.venv-sep/bin/audio-separator` (Linux/macOS).

#### Option B: Remote (Nusa Media Server)
Remote separation offloads vocal/instrument stem processing to a self-hosted **Nusa Media Server** (license required) or a licensed third-party GPU server hosting provider:
1. Open **Settings -> Vocal Remover / Stem Separation Engine**, check **Enable Vocal Remover**, and select **Audio Separation Machine: Remote**.
2. Enter the server details provided by your server administrator:
   - **Host**: Domain name or IP address of the Nusa Media Server (e.g. `example.com` or `192.168.1.50`). Ask to Administrator for server host.
   - **Port**: Server port number (e.g. `8000`). Ask to Administrator for server port.
   - **Token**: Access token for authentication (each token can be scoped or rate-limited by the server administrator).

*Note: Remote GPU server audio separation is currently in coming soon.*

### 4. Configuration Folder
Settings are stored in:
- **Windows**: `%APPDATA%\NusaMediaMux\settings.ini`
- **macOS**: `~/Library/Application Support/NusaMediaMux/settings.ini`
- **Linux**: `~/.config/NusaMediaMux/settings.ini`

You can open this folder anytime from **File -> Show Configuration Folder**.

### 5. Running as an MCP Server (Optional)
1. Enable **Enable MCP Server** in **Settings -> MCP Server** (or from the system tray right-click menu).
2. Point your MCP client configuration to:
   ```json
   {
     "command": "NusaMediaMux.exe",
     "args": ["--mcp"]
   }
   ```
   Keep the Nusa Media Mux GUI running if you want MCP `gui_*` tools to enqueue and start jobs in the live window.

---

## For Contributors: Building from Source

### Prerequisites
- **Rust toolchain** (1.85+ / Edition 2024): install via [rustup.rs](https://rustup.rs/).
- **Windows (GNU target)** *(if building with `x86_64-pc-windows-gnu` as configured in `Cargo.toml`)*: `w64devkit` / MinGW-w64 GCC, or use the standard MSVC toolchain (`x86_64-pc-windows-msvc`).
- **Linux**: C++ compiler, `pkg-config`, and Slint/X11/Wayland development libraries (`libfontconfig1-dev`, `libxkbcommon-dev`, etc.).

### Build & Run
```bash
# Clone the repository
git clone https://github.com/MerantiCorp/Nusa-Media-Mux-Desktop.git
cd nusa-media-mux

# Run in debug mode
cargo run

# Run unit tests
cargo test

# Build optimized release binary
cargo build --release
```
The compiled executable will be at `target/release/NusaMediaMux.exe` (or `target/release/NusaMediaMux` on Linux/macOS).

### Project Structure
```text
├── assets/                    # Assets like image, icon, etc
│   ├── nmx-icon.ico           # App icon for binary / executable file
│   ├── nmx-icon.svg           # App icon source code
│   ├── nmx.rc                 # Windows resource script for embedding the app icon and executable metadata
├── Cargo.toml                 # Package & release optimization config
├── build.rs                   # Slint UI compiler entrypoint (ui/appwindow.slint)
├── lang/
│   ├── en.json                # English UI strings (default fallback)
│   └── id.json                # Indonesian UI strings
├── ui/                        # Slint declarative UI files
│   ├── appwindow.slint        # Main window, menu bar, queue table, summary/tabs, modals
│   ├── settings.slint         # Settings panel
│   ├── output.slint           # Shared OutputEncodingConfig, DarkCheckBox, AudioWavePanel
│   ├── output_photo.slint     # Photo output configuration window
│   ├── output_audio.slint     # Audio output configuration window
│   ├── output_video.slint     # Video output configuration window
│   ├── output_youtube.slint   # YouTube download configuration window
│   ├── exif.slint             # EXIF, GPS & AI-detection inspector window
│   ├── logviewer.slint        # Real-time log viewer window
│   ├── about.slint            # About dialog
│   ├── config.slint           # AppInfo Slint global
│   └── lang.slint             # Lang Slint global
└── src/                       # Rust backend modules
    ├── main.rs                # Entrypoint, IPC bridge, UI callback wiring
    ├── config.rs              # App name, version, developer, license constants
    ├── settings.rs            # settings.ini persistence, tool resolution, native pickers
    ├── i18n.rs                # JSON localization loader & Slint Lang binding
    ├── queue.rs               # QueueEntry, AppState, destination collision & UI sync
    ├── render.rs              # Sequential encode/download worker & process runner
    ├── audio_separation.rs    # Demuxing, audio-separator execution, Karaoke L/R muxing
    ├── hardware_profile.rs    # GPU/VRAM/CPU detection & separation recommendations
    ├── windows.rs             # Secondary window launchers & tool readiness prompts
    ├── output.rs              # FFmpeg/YT-DLP checks, HW accel detection, L/R wave analysis
    ├── output_photo.rs        # Photo FFmpeg args builder
    ├── output_audio.rs        # Audio FFmpeg args builder
    ├── output_video.rs        # Video codec compatibility & FFmpeg args builder
    ├── output_youtube.rs      # YT-DLP probing & download args builder
    ├── exif.rs                # EXIF/XMP/PNG parser, GPS Maps URL, AI signature detector
    ├── logviewer.rs           # Thread-safe log buffer & Windows debug console
    ├── mcp.rs                 # MCP JSON-RPC 2.0 stdio server & GUI IPC client
    └── systray.rs             # Windows system tray icon & menu
```

### Adding a New Language
1. Copy `lang/en.json` to `lang/<country_code>.json` (for example `lang/ja.json`) and translate the string values.
2. Register the new language option in `src/i18n.rs` and `ui/settings.slint`.
3. Run `cargo test` to verify JSON parsing and key resolution.

---

## AI Acknowledgement

This codebase was written with the assistance of **Google Antigravity** AI. The development team has manually reviewed and verified the implementation to ensure that the application functions properly.
