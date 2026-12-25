<div align="center">

<img src="gui/azazel.svg" width="148" alt="AZAZEL Hell-Goat Emblem" />

# 𓄃 AZAZEL

**Hell-Goat AI Agent Suite — Native Desktop GUI + 60 FPS Rust TUI**

*Multi-account AI workspace with isolated OAuth profiles, automatic token rotation, hand-coded `AGY Powertool` telemetry HUD, and 1-click token-saving presets.*

[![Rust](https://img.shields.io/badge/Rust-Ratatui_0.29-f5cc2a?style=for-the-badge&logo=rust&logoColor=000)](https://ratatui.rs)
[![GUI](https://img.shields.io/badge/Desktop-GTK3_+_WebKit2GTK-ff6b22?style=for-the-badge&logo=linux&logoColor=000)](gui/azazel-gui.c)
[![FPS](https://img.shields.io/badge/Render-60–120_FPS-3ce08e?style=for-the-badge)](#)
[![License](https://img.shields.io/badge/License-MIT-ffee80?style=for-the-badge)](LICENSE)

</div>

---

```text
 █████╗ ███████╗ █████╗ ███████╗███████╗██╗
██╔══██╗╚══███╔╝██╔══██╗╚══███╔╝██╔════╝██║
███████║  ███╔╝ ███████║  ███╔╝ █████╗  ██║
██╔══██║ ███╔╝  ██╔══██║ ███╔╝  ██╔══╝  ██║
██║  ██║███████╗██║  ██║███████╗███████╗███████╗
╚═╝  ╚═╝╚══════╝╚═╝  ╚═╝╚══════╝╚══════╝╚══════╝
```

```text
     ⡠⠲⣶⡞⠋⢳⡦⣄⣀    ⣸⣇    ⣀⣠⢴⡞⠙⢳⣶⠖⢄
   ⣠⡊⢿⣄⣼⣷⣤⣾⡟⠁⣼⡷⣄ ⣰⣃⣘⣆ ⣠⢾⣧⠈⢻⣷⣤⣾⣧⣠⡿⢑⣄
  ⠰⢿⡿⠊    ⠉⠳⣾⢿⣿⣿⣷⡏  ⢹⣾⣿⣿⡿⣷⠞⠉    ⠑⢿⡿⠆
  ⣧⡔        ⠈⠻⣿⣿⣿⣟⣆⣰⣻⣿⣿⣿⠟⠁        ⢢⣼
  ⣉⠁          ⡹⣿⡿⢻⠟⠻⡟⢿⣿⢏          ⠈⣉
  ⠋⣂        ⡔⢎⠒⢜⠦⡴⢾⡷⢦⠴⡣⠒⡱⢢        ⣐⠙
   ⠐⠂   ⢀⣠⠤⠤⢿⣶⠍⠂⢱⡈⠈⠁⢁⡎⠐⠩⣶⡿⠤⠤⣄⡀   ⠐⠂
     ⢀⣴⣜⡳⠬⠭⠭⠽⢟⠘⠒⠦⠙⢻⡟⠋⠴⠒⠃⡻⠯⠭⠭⠥⢞⣣⣦⡀
    ⠈⠁       ⠈⢻⠦⢴⡌⢸⡇⢡⡦⠴⡟⠁       ⠈⠁
               ⢀⡐⡌⢸⡇⢡⢂⡀
                ⢷⡌⠈⠁⢡⡾
                ⣸⣌⣀⣀⣡⣇
               ⢠⠏⢿⢸⡇⡿⠹⡄
               ⡌ ⠸⣿⣿⠇ ⢡
                  ⢿⡿
                  ⠸⠇
```

---

## ✨ Why AZAZEL?

| Feature | Description |
| :--- | :--- |
| **🖥️ Native Desktop GUI** | Lightweight **GTK3 + WebKit2GTK** desktop shell (`~27 KB` C launcher) with hardware-accelerated Canvas animations & obsidian-gold UI/UX. |
| **⌨️ 60 FPS Rust TUI** | Pure **Rust + Ratatui + Crossterm** terminal interface featuring an isotropic Unicode Braille **Hell-Goat emblem** that never distorts at any window size. |
| **↻ Multi-Account Auto-Rotation** | Manage multiple accounts across **Claude**, **Codex**, **Gemini**, and **Custom APIs**. Auto-rotate on quota thresholds (`80%`/`90%`/`95%`/`100%`) using **Round-Robin**, **Highest Remaining Quota**, or **LRU**. |
| **🔐 Isolated OAuth Profiles** | Launch separate CLI login sessions using isolated `CLAUDE_CONFIG_DIR`, `CODEX_HOME`, and `HOME` directories under `~/.config/azazel/profiles/<id>`. API keys saved with `chmod 600`. |
| **✦ AGY Powertool HUD** | Hand-coded telemetry plugin featuring a **Context Window radial arc gauge**, live **Tokens/sec (`tok/s`) oscilloscope sparkline**, 5-bucket breakdown (`System`, `Codebase`, `Tools`, `Messages`, `Thinking`), and per-turn log. |
| **⚙ Token-Saving Presets** | 1-click configs including **Antigravity Ultra-Saver (~62%)**, **Claude Code Balanced (~42%)**, **Gemini Flash Routing (~55%)**, and **Local Ollama / vLLM (0 API cost)** — plus custom OpenAI/Anthropic-compatible endpoints. |
| **🎨 4 Built-in Themes** | `Hermes Gold`, `Hellfire Crimson`, `Cyber Jade`, `Solar Amber`. |

---

## 🏗️ Architecture

```mermaid
flowchart LR
  subgraph Native["Native Desktop Shell (azazel-gui)"]
    C["C Bridge (GTK3 + WebKit2GTK)"]
    Store["~/.config/azazel/\naccounts.json (0600)\nactive.env (0600)\nprofiles/<id>/"]
    C <--> Store
  end

  subgraph UI["Hardware-Accelerated UI (gui/index.html)"]
    Goat["Hell-Goat Dot-Matrix Engine\n(60–120 FPS + Embers + Blink)"]
    Pool["Multi-Account Auto-Rotation"]
    PT["AGY Powertool\n(Context Gauge & tok/s HUD)"]
    CFG["Config & Token-Saver Presets"]
  end

  subgraph TUI["Rust Terminal Engine (src/)"]
    RT["Ratatui 0.29 + Crossterm\nIsotropic Braille Hell-Goat"]
  end

  C <--> UI
  UI --> Pool
  Pool --> Store
```

---

## 🚀 Quickstart

### Prerequisites (Linux)
- **GUI**: `gcc`, `pkg-config`, `gtk+-3.0`, `webkit2gtk-4.1`
- **TUI**: `rustc` / `cargo` (1.75+)

### Build & Run Desktop GUI
```bash
gcc -O2 gui/azazel-gui.c -o gui/azazel-gui $(pkg-config --cflags --libs gtk+-3.0 webkit2gtk-4.1)
./gui/azazel-gui
```

### Build & Run Rust TUI
```bash
cargo build --release
./target/release/azazel
```

### Follow Active Rotated Account in Any Terminal
Every time AZAZEL rotates accounts or changes token-saving presets, it updates `~/.config/azazel/active.env` (`chmod 600`):
```bash
source ~/.config/azazel/active.env
```

---

## ⌨️ Controls & Console Commands

| Shortcut (TUI) | Action |
| :--- | :--- |
| `Tab` / `Shift+Tab` or `1`–`5` | Switch views (`Overview`, `Worktrees`, `Agents/IPC`, `Skills`, `Console`) |
| `↑` / `↓` or `j` / `k` | Navigate list items |
| `t` | Cycle theme (`Hermes Gold` → `Hellfire Crimson` → `Cyber Jade` → `Solar Amber`) |
| `r` | Rescan installed CLIs & `git worktree list` |
| `/` | Open command prompt |
| `q` / `Esc` | Quit |

**GUI Console Commands**:
`/login` · `/rotate` · `/exhaust` · `/powertool` · `/config` · `/ctx` · `/tps` · `/accounts` · `/status` · `/theme` · `/ipc <query>` · `/worktrees` · `/agents` · `/skills` · `/clear` · `/help`

---

## 📁 Project Structure

```text
azazel/
├── Cargo.toml
├── LICENSE
├── README.md
├── gui/
│   ├── azazel-gui.c     # Native GTK3 + WebKit2GTK bridge (accounts, env export, isolated CLI login)
│   ├── azazel.svg       # Custom Hell-Goat vector icon
│   └── index.html       # Desktop UI/UX, Auto-Rotation, AGY Powertool, Config & Presets
└── src/
    ├── main.rs          # 60 FPS Ratatui event loop
    ├── app.rs           # App state & command interpreter
    ├── ui.rs            # Dashboard & interactive tab views
    ├── goat.rs          # Isotropic Unicode Braille Hell-Goat renderer
    ├── banner.rs        # Animated 3D block-art banner
    └── data.rs          # IPC registry, CLI groups & live git/agent probes
```

---

<div align="center">
  <sub>Note: Quota percentages and <code>AGY Powertool</code> stream metrics run locally as an interactive HUD telemetry simulation; isolated CLI logins and <code>~/.config/azazel/</code> persistence execute natively via the GTK3/WebKit2GTK bridge.</sub>
</div>
