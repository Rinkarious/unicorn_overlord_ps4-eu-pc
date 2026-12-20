<div align="center">
  <img src="docs/assets/banner.webp" alt="Unicorn Overlord Europe PC Port — native EU runtime, mouse and keyboard, Rust launcher" width="100%">
</div>

<p align="center"><img src="docs/assets/launcher-icon.png" width="112" height="112" alt="Unicorn Overlord Europe launcher icon - glass-and-gold Unicorn Crown"></p>

<h1 align="center">Unicorn Overlord — Europe PC Port</h1>

<p align="center"><strong>A native Windows port and a real Rust desktop launcher with built-in PKG installation for the Europe PS4 release of Unicorn Overlord (CUSA35792 v01.05).</strong></p>

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-1f6feb?style=flat-square&logo=windows11&logoColor=white" alt="Platform: Windows 10/11 x64">
  <img src="https://img.shields.io/badge/game-CUSA35792%20v01.05-9a6b1f?style=flat-square" alt="Game: CUSA35792 v01.05">
  <img src="https://img.shields.io/badge/launcher-Native%20Rust%20desktop-dea584?style=flat-square&logo=rust&logoColor=white" alt="Launcher: Native Rust desktop">
  <img src="https://img.shields.io/badge/GPU-Vulkan%201.3-5a45c9?style=flat-square&logo=vulkan&logoColor=white" alt="GPU: Vulkan 1.3">
  <img src="https://img.shields.io/badge/license-GPL--2.0--or--later-2f7d4a?style=flat-square" alt="License: GPL-2.0-or-later">
</p>

<p align="center">
  <a href="https://recomplauncher.com"><picture><source media="(prefers-color-scheme: dark)" srcset="https://recomplauncher.com/assets/press/launcher/badge-light.svg"><img alt="Get it on RecompLauncher" src="https://recomplauncher.com/assets/press/launcher/badge-dark.svg" height="32"></picture></a>
</p>

<p align="center">
  <a href="#highlights">Highlights</a> ?
  <a href="#screenshots">Screenshots</a> ?
  <a href="#quick-start">Quick start</a> ?
  <a href="#recomplancher-setup">RecompLauncher</a> ?
  <a href="#graphics--performance">Performance</a> ?
  <a href="#input--controls">Controls</a> ?
  <a href="#settings">Settings</a> ?
  <a href="#architecture">Architecture</a> ?
  <a href="#build-from-source">Build</a> ?
  <a href="#credits--acknowledgements">Credits</a>
</p>

> [!IMPORTANT]
> **Unofficial fan project ? no game data is included.** You must own the game and supply your own **Europe `CUSA35792` v1.00 base PKG** and **v1.05 update PKG** (or an already merged dump). The launcher can extract and merge them for you with its bundled Orbis CLI. This project is not affiliated with or endorsed by ATLUS, SEGA, VanillaWare, Sony Interactive Entertainment, AMD or the upstream authors. Do not redistribute game files with this port.

## Highlights

- **Native Europe runtime** ? a verified, reproducible address map from the exact **CUSA36381 v01.04** reference to **CUSA35792 v01.05** enables the native renderer and PC features on the Europe build. No blind offset deltas and no CUSA36381-only assumptions.
- **Built-in PKG installer** ? choose your base game **v1.00** PKG and update **v1.05** PKG in the launcher. The bundled Orbis CLI extracts the base, merges the update, validates the merged eboot and selects the ready-to-play folder automatically ? with live phase, log and cancel controls. A standalone prompt-based script (`Prepare-Game.cmd`) does the same from the terminal.
- **Native Rust glass launcher** ? `UO-EU-Launcher.exe` is a real desktop application built with **Rust + eframe/egui**, not a localhost web page. It features frosted glass panels, large glowing buttons, embedded official Unicorn Overlord key art, logo, character renders and open-source fonts, plus a generated glass-and-gold **Unicorn Crown** app icon embedded in the executable, game validation, 18 settings, launch/stop control, live logs, controls reference and credits. **No browser, localhost server, Python or MSYS2 is needed on the host.**
- **Fully usable PC controls** ? native keyboard and mouse input, an **F1** keycap legend, an in-game **keyboard icon bar** (F2), unbounded pointer capture, **start/title menu mouse navigation on a virtual left stick** (proportional travel, natural repeat, exact reversal), direct mouse-driven battle-map glove cursor, wheel scrolling, controller support through SDL3, and input-aware button prompts.
- **Real in-game PC options** ? internal render resolutions from **720p to 4K**, aspect-ratio modes, spatial **FSR 1**, **RCAS/CAS** sharpening, **Anime4K**, VSync, FPS limit, button icons and 11 PC rows inside the game's own Options screen.
- **Save and Load verified** ? manual save to slot 01, restart, **Load Game**, and restoration of the saved tutorial-battle state were exercised at 1632?918 and 1920?1080 borderless.
- **Fixed fallback renderer** ? the shadPS4-edition build is preserved as a selectable fallback with the EU **white-dome / `FillShaderClear`** rendering bug disabled.
- **RecompLauncher-ready** ? `recomplauncher.json` validates against the official Draft-07 schema. Easy Setup asks for your base and update PKGs, runs the extraction/merge step automatically, then starts the game.

| | |
| --- | --- |
| **Target** | Unicorn Overlord ? Europe, `CUSA35792`, merged **v01.05** (`eboot.bin` SHA-256 `ddb096891afa19a92f58b4ce4acb63cda7e6b7c71390a24ef214bb4cfbe2d02f`) |
| **Default runtime** | Native EU `upstream\out\vwport.exe` ? 12,173,824 bytes, RelWithDebInfo `-O2 -g`, no LTO; virtual left-stick start-menu mouse + keyboard icon bar |
| **Fallback runtime** | Fixed shadPS4-edition `reference\uo-shadps4-edition\out\vwport.exe` ? 8,210,944 bytes |
| **Launcher** | `UO-EU-Launcher.exe` ? 8,516,608 bytes ? native Rust desktop app 0.3.1 (eframe/egui), glass UI, embedded official art & fonts, embedded .ico + version resources |
| **PKG installation** | Bundled Orbis CLI v0.6.0 (MIT/Apache-2.0) ? base v1.00 + update v1.05, live log, cancel, auto-validation |
| **Preparation helper** | `runner\uo-runner.exe` ? frozen upstream Python pipeline with embedded runtime; no host Python needed |
| **Recommended preset** | Native renderer ? `720p` internal render ? bilinear upscale (FSR 1 off) ? RCAS on ? 1920?1080 borderless ? VSync on |
| **Tested on** | Windows 11 x64 ? Intel Core i5-1235U ? 16 GB RAM ? Intel Iris Xe Graphics ? Vulkan 1.3.280 |
| **Clean release** | 1,593 files · 326,080,368 bytes (~310.97 MB) · **no game data, saves, tests, logs or caches** |

## Screenshots

<table>
  <tr>
    <td width="58%" valign="top">
      <a href="docs/assets/launcher.webp"><img src="docs/assets/launcher.webp" alt="Native Rust glass launcher ? Command Center with official Unicorn Overlord key art and glowing Launch Game button" width="100%"></a><br>
      <sub><b>Native glass launcher</b> ? Command Center with embedded official key art, game validation and glowing Launch / Stop buttons. No browser or localhost.</sub>
    </td>
    <td width="42%" valign="top">
      <a href="docs/assets/battle.webp"><img src="docs/assets/battle.webp" alt="Tutorial battle in the native Europe runtime" width="100%"></a><br>
      <sub><b>Tutorial battle</b> ? native 1920?1080 capture with maps, units, HUD and tutorial prompt.</sub>
    </td>
  </tr>
  <tr>
    <td width="58%" valign="top">
      <a href="docs/assets/keyboard-hud.webp"><img src="docs/assets/keyboard-hud.webp" alt="In-game keyboard icon bar with gold-rimmed keycaps on the title screen" width="100%"></a><br>
      <sub><b>In-game keyboard icon bar</b> — keycap prompts follow the active keyboard/mouse bindings on the title/menu and battle-map layouts; <b>F2</b> toggles it.</sub>
    </td>
    <td width="42%" valign="top">
      <a href="docs/assets/controls-legend.webp"><img src="docs/assets/controls-legend.webp" alt="F1 keycap legend overlay on the title screen" width="100%"></a><br>
      <sub><b>F1 keycap legend</b> — every keyboard binding drawn as a keycap, with mouse and capture notes.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/launcher-setup.webp"><img src="docs/assets/launcher-setup.webp" alt="Built-in PKG installer page with base PKG, update PKG and output folder controls" width="100%"></a><br>
      <sub><b>Built-in PKG installer</b> ? pick your base v1.00 and update v1.05 packages; extract, merge and validate in one click.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/launcher-settings.webp"><img src="docs/assets/launcher-settings.webp" alt="Glass settings page with renderer, resolution and sharpening controls" width="100%"></a><br>
      <sub><b>Settings</b> ? all 18 real runtime settings, including the live Keyboard icon bar toggle, with segmented choices, gold sliders and toggles.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/prologue.webp"><img src="docs/assets/prologue.webp" alt="Prologue garden scene in the rain" width="100%"></a><br>
      <sub><b>Prologue</b> ? rainy courtyard scene rendered cleanly without the old bloom artifact.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/stage-menu.webp"><img src="docs/assets/stage-menu.webp" alt="Stage Menu opened over the battle map" width="100%"></a><br>
      <sub><b>Stage Menu</b> ? unit overview, conversations, system, stage controls and Save.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/save-slot.webp"><img src="docs/assets/save-slot.webp" alt="Manual save slot 01 populated with Prologue stage data" width="100%"></a><br>
      <sub><b>Manual save</b> ? slot 01 written and shown populated after confirmation.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/launcher-icon.png"><img src="docs/assets/launcher-icon.png" width="150" height="150" alt="Generated Unicorn Crown launcher icon"></a><br>
      <sub><b>Launcher icon</b> — original glass-and-gold Unicorn Crown, embedded as a 16–256 px .ico in the EXE and window.</sub>
    </td>
  </tr>
</table>

<details>
<summary><b>More screenshots</b> ? title screen, Load Game, 720p benchmark preset, controls and credits pages</summary>
<br>
<table>
  <tr>
    <td width="50%" valign="top"><a href="docs/assets/title.webp"><img src="docs/assets/title.webp" alt="Title screen with Load Game selected" width="100%"></a><br><sub>Title screen with a save present.</sub></td>
    <td width="50%" valign="top"><a href="docs/assets/load-game.webp"><img src="docs/assets/load-game.webp" alt="Load Game selected on the title screen" width="100%"></a><br><sub>Load Game flow after restarting the runtime.</sub></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><a href="docs/assets/battle-default.webp"><img src="docs/assets/battle-default.webp" alt="Tutorial battle using the 720p bilinear default preset" width="100%"></a><br><sub>Final 720p bilinear default preset during the benchmark confirmation capture.</sub></td>
    <td width="50%" valign="top"><a href="docs/assets/launcher-controls.webp"><img src="docs/assets/launcher-controls.webp" alt="Native launcher controls page with keyboard, mouse and gamepad mappings" width="100%"></a><br><sub>Native launcher Controls page ? keyboard, mouse and Xbox / DualShock 4 reference.</sub></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><a href="docs/assets/launcher-about.webp"><img src="docs/assets/launcher-about.webp" alt="Native launcher About and Credits page with official character art" width="100%"></a><br><sub>About &amp; Credits page with official character renders.</sub></td>
    <td width="50%" valign="top"><a href="docs/assets/launcher-settings.webp"><img src="docs/assets/launcher-settings.webp" alt="Runtime settings page" width="100%"></a><br><sub>Live and restart-tagged runtime settings, persisted to vw.ini.</sub></td>
  </tr>
</table>
</details>

## Quick start

### What you need

| Requirement | Details |
| --- | --- |
| **OS** | Windows 10 x64 (1903+) or Windows 11 |
| **GPU** | A Vulkan 1.3 capable GPU and current driver. Tested on **Intel Iris Xe**; the native renderer requires the standard modern Vulkan features listed in the upstream README. |
| **Game packages** | Your own **Europe CUSA35792 base game PKG (v1.00)** and **update PKG (v1.05)** ? or an already extracted, merged v01.05 dump folder (~7.4 GB). |
| **Release** | The clean `UnicornOverlordEU-portable` package (~311 MB). In the development workspace it lives at `dist\UnicornOverlordEU-portable\`. |
| **Disk space** | About **9 GB free** during extraction (base + update + rollback backup). |
| **Host tools** | **None** for the portable release ? no Python, MSYS2, browser or external Orbis install. The bundled Orbis CLI is included. |

### 1. Install from your PKG files (recommended)

The native launcher can set up the dump for you:

1. Run **`UO-EU-Launcher.exe`** (or `Launcher.cmd`) from the portable package.
2. Open **Extract PKGs** in the sidebar.
3. Under **01 ? Base game PKG ? v1.00**, click **Browse base PKG** and choose your own Europe base package.
4. Under **02 ? Update PKG ? v1.05**, click **Browse update PKG** and choose your matching Europe update package.
5. Keep the default output folder (`<launcher data>\game\CUSA35792-base`) or choose another new/empty folder. Existing non-empty folders are refused.
6. Click **EXTRACT & MERGE PKGs**. The launcher runs the bundled Orbis CLI, shows each phase and the live log, verifies the merged `eboot.bin` SHA-256 against the supported Europe v1.05 build, and selects the new folder automatically.
7. Click **GO TO PLAY**, then **LAUNCH GAME**.

You can cancel a running extraction; the launcher stops Orbis and removes the partial output. A failure shows the reason in the status line and log.

**Standalone script:** if you prefer a terminal prompt, run **`Prepare-Game.cmd`** (or `powershell -ExecutionPolicy Bypass -File scripts\prepare-game.ps1`). It asks for the base PKG, update PKG and output folder, uses the bundled Orbis CLI, validates the merged build, and saves the new folder into the launcher's default state. Pass `-CheckOnly` to validate your inputs without extracting, or `-Help` for usage.

**Already have a merged dump?** Open **Play ? Your Europe dump**, choose or paste the folder, click **VALIDATE FOLDER**, then **USE THIS FOLDER**.

The merged folder must match this identity:

| Field | Value |
| --- | --- |
| Title ID | `CUSA35792` |
| Region | Europe (`EP0177-CUSA35792_00-UNICORNOVERLORD0`) |
| APP_VER / master version | `01.05` / `01.00` |
| `eboot.bin` | 23,387,464 bytes ? SHA-256 `ddb096891afa19a92f58b4ce4acb63cda7e6b7c71390a24ef214bb4cfbe2d02f` |
| Merged dump | 53 files ? 7,396,616,846 bytes |

Other regions, unmerged dumps or modified `eboot.bin` files are refused with a clear validation error. `sce_sys/license.info` is skipped during extraction (no key slot 2) and is not required.

### 2. Launch

```powershell
cd "path\to\UnicornOverlordEU-portable"
.\UO-EU-Launcher.exe
# or:
.\Launcher.cmd
```

1. **Play** ? **LAUNCH GAME**. The native EU runtime is selected by default; **STOP** ends it cleanly.
2. For the best Iris Xe battle performance, use **Borderless**, **Render resolution 720p**, **FSR 1 off**, **VSync on** (available as quick chips on the Play page and in Settings; the RecompLauncher preset already uses these).
3. For the preserved fallback, switch **Renderer ? shadPS4 fallback (white-dome fix)** on the Play page or in Settings. Renderer changes apply on the next launch.
4. **Logs** shows the live runtime output; **Controls** lists keyboard, mouse and gamepad mappings; **About & Credits** lists licenses and sources.

The launcher is a native Rust desktop window built with eframe/egui. It does **not** start a local HTTP server or open a browser. Settings are saved to `launcher\data\vw.ini`, logs to `launcher\data\logs\`, and game saves live under `launcher\data\run\user\savedata\`.

### Release layout

```text
UnicornOverlordEU-portable/
?? UO-EU-Launcher.exe              Native Rust desktop launcher (eframe/egui glass UI)
?? Launcher.cmd                    Convenience launcher
?? Prepare-Game.cmd                Prompt-based PKG extraction / merge script
?? scripts/prepare-game.ps1        Standalone interactive setup script
?? tools/orbis/orbis.exe           Bundled Orbis CLI v0.6.0 (extract + merge)
?? runner/
?  ?? uo-runner.exe                Frozen upstream preparation/launch helper
?  ?? _internal/                   Embedded runtime for the helper
?? upstream/out/
?  ?? vwport.exe                   Default native EU runtime
?  ?? *.dll                        Bundled CLANG64 runtime libraries
?? reference/uo-shadps4-edition/out/
?  ?? vwport.exe                   Fixed shadPS4 fallback runtime
?  ?? *.dll                        Bundled runtime libraries
?? recomplauncher.json             RecompLauncher Easy Setup manifest
?? licenses/                       Upstream, Orbis, DLL, embedded-runtime and Rust notices
?? PACKAGE-INFO.txt                Build time, hashes, runtime identities
?? THIRD-PARTY-DLLS.txt            Every bundled DLL with hash and package
?? README.md                       Portable-package notes
?? docs/EU_CUSA35792.md            Full technical and verification log
```

**Not included:** game packages, dumps, CPK files, saves, tests, logs, evidence, caches or staging files.

## RecompLauncher setup

[RecompLauncher](https://github.com/elripalda/RecompLauncher) is an open-source launcher for recompilation and PC-port projects. The release root contains a **schema-validated** [`recomplauncher.json`](recomplauncher.json) manifest with a **prepare step** that extracts and merges your PKGs automatically.

| Manifest field | Value |
| --- | --- |
| Game input | File input `game` ? your Europe `CUSA35792` v1.00 base game `.pkg` |
| Update input | File input `update` ? your matching Europe `CUSA35792` v1.05 update `.pkg` |
| Prepare step | `UO-EU-Launcher.exe --prepare-from-pkg --base-pkg={input:game} --update-pkg={input:update} --state-dir={data}` |
| Prepare output | `{data}/game/CUSA35792-base` (declared in `prepare.done` with eboot, CPKs and param.sfo) |
| Start command | `UO-EU-Launcher.exe --game={data}/game/CUSA35792-base --state-dir={data} --autolaunch` |
| Configuration | `{data}/vw.ini`, with the 18 real runtime settings and 720p/bilinear/borderless defaults |
| Saves | `{data}/run/user/savedata` |
| Schema check | Official Draft-07 schema: **0 errors** |
| Setup flow check | Verified with the real base + update PKGs: progress lines, 7,396,616,846-byte validated dump, and `progress 1 Already built` on repeat |

**What works locally today:** add the package folder as a local build/import in RecompLauncher. Easy Setup asks for the base and update PKGs, runs the extraction/merge step with progress output, then starts the game. If a PKG is wrong, the step prints `wrong-input game ?` or `wrong-input update ?` so Easy Setup lets you re-pick that file. Repeated setups detect the existing validated dump and exit immediately with `progress 1 Already built`.

**What remains for public one-click setup:**

1. Publish the package as a ZIP with `recomplauncher.json` at the archive root (for example `UnicornOverlordEU-v0.3.1-Windows-x64.zip`) to a real release host.
2. List the project on RecompLauncher so it can download and install that release.

No public download URL, release listing or one-click installer is claimed until that external publishing step is completed.

## Graphics & performance

### Graphics options

| Feature | Values | Notes |
| --- | --- | --- |
| **Renderer** | Native (default) / shadPS4 fallback | Restart required |
| **Render resolution** | `native` (1080p), `720p` (default), `900p`, `1800p`, `4K` | Native renderer; applied at launch. The runtime also accepts experimental `1440p` via configuration/CLI. |
| **Aspect ratio** | `16:9` (default), `16:10`, `21:9` *, `32:9` * | *Experimental ultrawide; restart required |
| **Display mode** | Windowed, Borderless, Fullscreen | Launcher default: Windowed / Fit screen. 1920×1080 borderless is the benchmark/RecompLauncher preset. |
| **VSync / FPS limit** | On (default) / Off; Off (60), 50, 45, 40, 30 | Live |
| **FSR 1** | Off (default) / On | Spatial EASU upscaling — runs only when the window is larger than the rendered image |
| **RCAS / CAS** | On (default), strength 75% | Sharpening; when FSR 1 is off it acts as CAS. Live |
| **Anime4K** | Off / Fast / Quality | Line-art upscaler; costs additional GPU time |
| **In-game PC options** | 11 rows in System → Options | Plus in-engine gameplay toggles (True Zenoiran unlock, battle preview, battle timer freeze) |

The **Insert** key (or **R3 + L2** on a controller) opens the runtime's own settings overlay. Remapped keys and buttons are stored as `key_map` / `pad_map` in `vw.ini`; the launcher preserves those entries.

### Tutorial-battle benchmark

<img src="docs/assets/performance-battle.png" alt="Tutorial battle FPS chart on Intel Iris Xe" width="100%">

**Method:** verified saved tutorial-battle profile copied per run (original saves untouched), 1920×1080 borderless, identical load path, **15 s warmup excluded**, **35 s measured** (seven 5 s windows), no periodic frame dumps or input during measurement. Hardware: Intel Core i5-1235U, 16 GB RAM, Intel Iris Xe Graphics, Windows 11, Vulkan 1.3.280.

| Configuration (1920×1080 borderless) | Build | Mean FPS | Median | 1% low (avg) | Worst frame |
| --- | --- | ---: | ---: | ---: | ---: |
| Native 1080p | Release + LTO | 34.56 | 33.06 ms | 27.3 | 83.2 ms |
| 900p + FSR 1 + RCAS | Release + LTO | 34.71 | 33.03 ms | 26.3 | 133.5 ms |
| 720p bilinear | Release + LTO | 45.26 | 16.88 ms | 24.5 | 149.2 ms |
| 720p + FSR 1 + RCAS | Release + LTO | 38.07 | 32.32 ms | 23.0 | 133.4 ms |
| 540p + FSR 1 + RCAS | Release + LTO | 39.80 | 17.02 ms | 23.1 | 133.4 ms |
| 720p + FSR 1 + RCAS | RelWithDebInfo, no LTO | 38.53 | 32.26 ms | 24.7 | 99.8 ms |
| **720p bilinear — final default** | **RelWithDebInfo, no LTO** | **43.79** | **17.08 ms** | **28.8** | **116.2 ms** |

- **Why 720p bilinear is the default:** it gives the best balance of average FPS, median frame time and readable UI on the tested Iris Xe. FSR 1 + RCAS at 720p is sharper in still images but adds GPU cost (~20% lower FPS); 540p FSR 1 is visibly softer and was not chosen just for a higher average; 900p + FSR 1 gave no meaningful gain over native 1080p.
- **Native 1080p is sharper** (~34.6 FPS) and remains one setting away when image quality matters more than frame rate.
- **Release/LTO showed no measurable win** over the RelWithDebInfo build for this workload, so the final runtime stays RelWithDebInfo. No unsafe fast-math or architecture-specific hacks are used.
- **Stable 60 FPS was not reached** on this Iris Xe in the saved tutorial battle. The steady base is above 30 FPS; the remaining cost is primarily the ~3,650-draw 2D workload and VSync cadence.
- Representative native captures show roughly **58–60 FPS in title/dialogue scenes** and **26–32 FPS in battle/menu captures** at 1920×1080. Those capture runs include input automation and frame dumps and are not a benchmark replacement.
- The fixed shadPS4 fallback measures roughly **28–29 FPS** in title/story and **17–20 FPS** in battle on the same machine.

> [!NOTE]
> **Why is FSR 3.1 Frame Generation not included?**
> AMD's FSR 3.1 Frame Generation requires per-pixel motion vectors, depth, camera jitter, reactive/transparency masks, **required separate UI composition**, and a FidelityFX DX12/Vulkan frame-generation swapchain. AMD also recommends interpolating from at least **60 FPS** pre-interpolation and advises against sub-30 base frame rates. This 2D sprite renderer/presenter produces none of those inputs and targets ~34–46 FPS. Implementing it would require new renderer-level sprite/UI motion-vector and presentation-swapchain work — not a toggle. The project therefore does **not** expose FSR 3.1 Frame Generation and does **not** pass off frame duplication or present smoothing as frame generation. Real spatial **FSR 1 + RCAS** and internal render-resolution control are the supported performance path. Full analysis: [`docs/EU_CUSA35792.md` §20.2](docs/EU_CUSA35792.md#202-frame-generation-precise-blocker-fsr-31-rejected).

## Input & controls

| Action | Keyboard / mouse | Gamepad |
| --- | --- | --- |
| Move (left stick) | `W A S D` | Left stick |
| Battle-map camera (right stick) | Arrow keys | Right stick |
| Menus / start screen | `W A S D`, arrows, mouse movement (**virtual left stick**, proportional hold), wheel | D-pad / left stick |
| Cross / confirm | `Space` or left click | Xbox `A` / DualShock 4 Cross |
| Circle / cancel | `Left Shift` or right click | Xbox `B` / DualShock 4 Circle |
| Square / Triangle | `E` / `Q` | Xbox `X` / `Y` · DualShock Square / Triangle |
| L1 / R1 | `1` / `3` | LB / RB · L1 / R1 |
| L2 / R2 | `R` / `F` | Triggers |
| L3 / R3 | `Z` / `C` | Stick clicks |
| D-pad | `I J K L` | D-pad |
| Options | `Enter` | Xbox Menu / DualShock Options |
| Touchpad | `Tab` (left) / `Backspace` (right) | Xbox Back / DualShock touchpad |
| Keyboard legend | `F1` toggles the keycap legend | — |
| In-game key icons | `F2` toggles the on-screen keyboard icon bar | — |
| Runtime overlay | `Insert` | `R3 + L2` |

- **Pointer capture:** while the game window is focused and the overlay is closed, SDL relative mouse mode captures the pointer. Menu movement and the battle-map glove cursor are therefore unbounded — they never stop when a physical mouse reaches a desktop or window edge. Losing focus or opening the overlay releases the pointer; `VW_MOUSE_CAPTURE=0` restores edge-limited motion.
- **Start/title and menu mouse = virtual left stick:** mouse travel is accumulated in points. Every **24 points** (at a 918-high reference window) pushes a virtual left stick for **150 ms** along that axis; while the hold lasts the pad sample carries `left_x`/`left_y` exactly like a held stick, so the game does its own repeat and a longer movement moves through the menu just like holding a thumbstick. Equal reverse travel cancels the hold and returns to the same item. Verified on the real title window: a 100-point flick moved New Game → Load Game → Library → System → Exit Game. Wheel notches remain one-sample D-pad scroll pulses. This is still not absolute hover/hit-testing — the game has no generic menu hit-test hook.
- **Battle map:** the game's own glove cursor follows the mouse directly (the user confirmed in-game camera/glove movement already works perfectly); left click selects or targets, right click cancels, arrow keys move the camera.
- **Keyboard icons in game:** an on-screen **keyboard icon bar** draws gold-rimmed keycaps for the current bindings while keyboard/mouse is the latest active device (menu layout: WASD Navigate, Space Confirm, Left Shift Back, Enter Options, Tab Touchpad, F1 Keys; battle-map layout: mouse Cursor, LMB Select, RMB Back, arrows Camera, Options, F1 Keys). It hides when a controller is the last device, respects remapped keys, toggles with **F2**, and has a live **Keyboard icon bar** switch in Settings. **F1** opens the full keycap legend. The launcher Controls page reflects this.
- **Controller prompts:** `button_icons` can follow the last active device (**Auto**) or be forced to **PlayStation**, **Xbox** or **Nintendo**. Keyboard/mouse play shows the game's Xbox-letter fallback sprites plus the overlay keycap bar, because the game has no keyboard glyph sprite set. These input/HUD additions are in the default native EU runtime; the optional shadPS4 fallback binary is unchanged.
- **Focus safety:** the capture recentre warp is ignored for 180 ms after focus/overlay changes, so the title selection and glove cursor never jump; losing focus or opening the overlay releases the pointer and clears held input state (a 1 px real mouse nudge switches the active device to keyboard without moving an item). Controller input uses SDL3 (Xbox and DualShock mappings, hotplug/reconnect, remapping via `key_map`/`pad_map`). Physical Xbox and DualShock 4 hardware and audible audio quality were not available on the test machine and remain unverified by hardware testing.

## Settings

The Rust launcher exposes **18 real runtime settings**. Changes marked **Live** apply on the next frame; **Restart** options are read at launch and require stopping/relaunching the game.

| Group | Key | Launcher default | Applies | Notes |
| --- | --- | --- | --- | --- |
| Display | `renderer` | `native` | Restart | `native` = verified EU native hooks; `shadps4` = fixed white-dome fallback |
| Display | `display_mode` | `windowed` | Live | `windowed`, `borderless`, `fullscreen`; RecompLauncher preset uses `borderless` |
| Display | `window_size` | `auto` | Live | Windowed height: Fit screen, 720p, 900p, 1080p, 1440p, 4K |
| Display | `render_resolution` | `720p` | Restart | Native renderer only: Native 1080p, 720p, 900p, 1800p, 4K |
| Display | `aspect_ratio` | `16:9` | Restart | Native renderer only: 16:9, 21:9 (experimental), 32:9 (experimental), 16:10 |
| Display | `vsync` | `1` (on) | Live | FIFO presentation synchronized to the display |
| Display | `fps_limit` | `0` (Off, 60) | Live | Also 50, 45, 40 or 30 |
| Upscaling | `fsr1` | `0` (off) | Live | Spatial FSR 1 EASU; active when the window is larger than the rendered image |
| Upscaling | `rcas` | `1` (on) | Live | RCAS when upscaling, CAS at matching/downscaling sizes |
| Upscaling | `rcas_strength` | `75` | Live | 0 = sharpest, 100 = softest |
| Upscaling | `anime4k` | `0` (off) | Live | 0 off, 1 Fast, 2 Quality |
| Controls | `stick_dead_zone` | `15` | Live | 0–40% dead zone |
| Controls | `button_icons` | Auto (`""`) | Live | `""` Auto, `playstation`, `xbox`, `nintendo` |
| Controls | `keyboard_hud` | `1` (on) | Live | In-game keycap prompt bar for keyboard/mouse; F2 toggles it |
| Advanced | `show_fps` | `0` (off) | Live | FPS overlay |
| Advanced | `frames_queued` | `1` | Restart | GPU frames allowed ahead: 1, 2 or 0 (unbounded) |
| Advanced | `deferred_readback` | `1` (on) | Restart | Deferred guest image readbacks |
| Advanced | `stale_readback` | `1` (on) | Restart | Allow last completed readback copy |

`vw.ini` also stores input remapping (`key_map`, `pad_map`); the launcher leaves those strings untouched. Settings live in `launcher\data\vw.ini` unless `--state-dir`, `--data-dir` or `RECOMPLAUNCHER_DATA` overrides the state location.

## Save data & logs

| Path (relative to state directory) | Contents |
| --- | --- |
| `vw.ini` | Runtime and launcher settings |
| `state.json` | Last selected game folder / launcher state |
| `logs\launch-*.log` | Launcher launch logs |
| `run\logs\last_run.log` | Full runtime/helper log for the newest run |
| `run\user\savedata\1\CUSA35792\` | Game profile: `GLOBALDATA`, `SAVEDATA1`, etc. |

**Verified save flow:** title → New Game → prologue → tutorial battle → Stage Menu → Save → manual slot 01 → confirm Yes → slot 01 shows *Stage Prologue* data → quit/restart → title **Load Game** → slot 01 → Load? Yes → **saved tutorial-battle HUD restored**. Slot file remains the same across reload. Tested at both **1632×918** and **1920×1080 borderless**. Long-session stability and every story branch beyond the verified prologue/tutorial segment have not been exhaustively tested.

## Architecture

> [!NOTE]
> **This is not an AOT static recompiler or an emulator.** The PS4 and PC share the x86-64 CPU architecture, so the game's own executable runs directly on the PC CPU. The port supplies the PS4 system services and GPU layer around it, applies verified per-build patches, and draws through Vulkan.

```mermaid
flowchart LR
    PKG["Your own Europe PKGs<br/>base v1.00 + update v1.05"] --> ORB["Bundled Orbis CLI<br/>extract + merge"]
    ORB --> DUMP["Merged Europe dump<br/>CUSA35792 v01.05"]
    DUMP --> L["Native Rust glass launcher<br/>UO-EU-Launcher.exe (eframe/egui)"]
    L -->|"SFO + eboot SHA-256"| V{"Identity valid?"}
    V -->|"No"| E["Inline error + toast"]
    V -->|"Yes"| H["Frozen upstream helper<br/>runner/uo-runner.exe"]
    H --> N["Native EU runtime<br/>upstream/out/vwport.exe"]
    H -.->|"renderer=shadps4"| S["Fixed shadPS4 fallback<br/>reference/.../vwport.exe"]
    N --> VK["Vulkan 1.3 presenter<br/>FSR 1 / RCAS / Anime4K"]
    S --> VK
    N --> I["SDL3 input + ImGui overlay<br/>mouse, keyboard, gamepads"]
    L --> C["vw.ini ? logs ? saves"]
```

### Runtime layers

1. **Built-in PKG installer (bundled Orbis CLI):** `UO-EU-Launcher.exe` extracts the base v1.00 PKG, merges the update v1.05 PKG (`orbis install --merge`), validates the resulting `eboot.bin` and `param.sfo`, and selects the merged folder. The same workflow is scriptable through `Prepare-Game.cmd` / `scripts\prepare-game.ps1` and `--prepare-from-pkg` for RecompLauncher. Orbis exit code 3 during base extraction (optional entries such as `license.info` skipped) is accepted; the merged identity is always verified.
2. **Preparation (upstream scripts, run through the frozen helper):** reads `eboot.bin`, applies relocations, links bundled system modules (`libc`, `Fios2`, `NpToolkit2`, `NpCppWebApi`, `JobManager`) into the prepared image.
3. **Loader (`src/probe.c`):** maps the prepared image, applies small per-build patches, and enters the original game code. On Europe `CUSA35792` it reports **0 missing imports**, **160 HLE symbols**, **29 graphics entries hooked**, 11 PC Options rows, Exit Game entries, the mouse hook and 25 button-icon groups.
4. **Runtime (`src/runtime_*.c`):** PS4 services used by the game ? threads, memory, files, audio, video decoding, controllers, saves, PSN stand-ins, and input/mouse handling.
5. **Native renderer (`src/native_*.c`, `gpu/platform/`):** hooks the game's statically linked Gnmx graphics calls and draws with Vulkan. GPU shaders are translated to SPIR-V from your executable at first start; there is no full GPU emulation on this path.
6. **Fallback renderer (`patches/shadps4-fill-shader-clear-fix.patch`):** vendored shadPS4 video core from upstream's `shadps4-edition` branch, used only if selected. The patch disables the `FillShaderClear` HLE fast path by default because the EU additive glow target accumulated to white.
7. **Native Rust launcher (`launcher-rs/`):** real desktop app built with **eframe/egui** ? custom-painted glass cards, glowing buttons, embedded official key art, logo, character renders and OFL fonts. It validates dumps, edits all 18 settings, launches/stops the frozen helper, streams run logs and carries an embedded multi-resolution icon/version resource. There is **no local HTTP server and no browser UI**. The frozen helper embeds the upstream Python runtime with PyInstaller, so the end user does not need Python installed.

### Verified Europe address map

The Europe build is supported through a checked map from the exact supplied **CUSA36381 v01.04** reference executable to the **CUSA35792 v01.05** EU executable:

| Metric | Result |
| --- | --- |
| Reference `eboot.bin` | CUSA36381 v01.04 · 23,395,164 bytes · SHA-256 `DE8E4970AE6AB39278BD61CD7818D7844ADF934E1909E1356476A28D239414C4` |
| Target `eboot.bin` | CUSA35792 v01.05 · 23,387,464 bytes · SHA-256 `ddb096891afa19a92f58b4ce4acb63cda7e6b7c71390a24ef214bb4cfbe2d02f` |
| Unique code sites | **128 / 128** unique in both images |
| Relations / BSS globals / verified ranges | **33 / 3 / 41** |
| Imports | **720 / 720**, normalized hash `c0f43cab…26da8` |
| Feature sites | native renderer 29 · render resolution 13 · aspect ratio 24 · button icons 1 · exit game 30 · mouse cursor 11 · options rows 9 · gameplay patches 8 · text wrap 3 |
| Validation | `RESULT: PASS`; 15 map tests; regeneration stable; ambiguous, missing or non-unique sites are refused; no blind offset delta |

Tools and map: [`upstream/tools/re/eu_cusa35792_map.json`](upstream/tools/re/eu_cusa35792_map.json) · [`upstream/tools/re/README.md`](upstream/tools/re/README.md). The map is generated from the two real executables; it does not reuse Dragon's Crown Pro code bytes or tables.

### Repository layout

| Path | Purpose |
| --- | --- |
| `upstream/` | Base port source (`hachi23/unicorn_overlord_pc` v1.8.0) + native EU mapping, input, mouse, overlay and EU profile changes |
| `patches/` | Fallback renderer fix (`shadps4-fill-shader-clear-fix.patch`, applied to upstream's `shadps4-edition` branch) |
| `launcher-rs/` | Native Rust desktop launcher (eframe/egui), backend validation/PKG extraction, unit tests (`Cargo.toml`, `src/`) |
| `launcher-rs/assets/` | Official key art, logo, character renders, screenshots and OFL fonts, plus the original generated `icon/` (SVG, PNG, ICO, RC, generator) embedded into the launcher (`SOURCES.md` lists origins) |
| `third_party/orbis/` | Bundled Orbis CLI v0.6.0 binary + MIT/Apache-2.0 licenses and source note |
| `scripts/prepare-game.ps1` + `Prepare-Game.cmd` | Standalone interactive base/update PKG extract-and-merge script |
| `recomplauncher.json` | Schema-validated RecompLauncher manifest with PKG inputs, prepare step and headless start |
| `upstream/tools/re/` | EU map builder, validator, JSON map and tests |
| `docs/EU_CUSA35792.md` | Complete session-by-session technical log and verification evidence |
| `docs/DCP_REFERENCE_REVIEW.md` | Source-level review of the Dragon's Crown Pro PC architecture and transferable ideas |
| `docs/assets/` | Compressed images used by this README |

Build outputs such as `dist/UnicornOverlordEU-portable/`, `runner/`, `upstream/out/` and local verification captures under `docs/evidence/`, `logs/` and `dump/` are intentionally **not tracked in Git**. The repository contains source, mapping data, bundled Orbis CLI, tests, documentation and README images only ? never game files or saves.

## Build from source

### Prerequisites

- **Windows / MSYS2 CLANG64** for the C/C++ native runtime: Clang, CMake, Ninja, pkg-config, Vulkan headers/loader, SDL3, FFmpeg, nasm, glslang.
- **Rust 1.95+ and Cargo** for the native launcher (`launcher-rs/`). Its dependencies are `eframe` 0.38 (egui) and `image` 0.25; the launcher paints its own glass panels and ambient background. The first build downloads those crates from crates.io.
- **Python 3.10+** for upstream preparation scripts, tests and map tooling; **PyInstaller 6.22.3** only when rebuilding the frozen helper.
- **Orbis CLI v0.6.0** is already bundled in `third_party/orbis/` (repository) and `tools/orbis/` (release); no separate install is needed.
- No Node.js or browser is needed for the native launcher.

### 1. Native EU runtime

From the MSYS2 CLANG64 shell:

```bash
pacman -Sy --noconfirm --needed git patch make tar xz \
  mingw-w64-clang-x86_64-toolchain mingw-w64-clang-x86_64-cmake \
  mingw-w64-clang-x86_64-ninja mingw-w64-clang-x86_64-pkgconf \
  mingw-w64-clang-x86_64-python mingw-w64-clang-x86_64-nasm \
  mingw-w64-clang-x86_64-vulkan-headers mingw-w64-clang-x86_64-vulkan-loader \
  mingw-w64-clang-x86_64-glslang mingw-w64-clang-x86_64-sdl3 \
  mingw-w64-clang-x86_64-ffmpeg

cd upstream
bash build.sh
```

This builds `upstream/out/vwport.exe`. The upstream helper then prepares/caches the game image on launch. Manual preparation commands for development are:

```bash
python scripts/prepare.py    ../dump/CUSA35792-base --out ../run-eu/out
python scripts/link_libc.py  ../dump/CUSA35792-base --out ../run-eu/out
python scripts/link_modules.py ../dump/CUSA35792-base --out ../run-eu/out
```

### 2. Validate the EU map (optional)

If you have generated Ghidra-friendly ELFs for both builds:

```bash
cd upstream
python tools/re/eu_map_tool.py \
  --old ../re-cusa36381/re/eboot_ghidra.elf \
  --new ../run-eu/re/eboot_ghidra.elf \
  --map tools/re/eu_cusa35792_map.json
python -m unittest tests.test_eu_map
```

### Fallback patch

The fixed shadPS4 fallback is built from upstream's `shadps4-edition` branch with [`patches/shadps4-fill-shader-clear-fix.patch`](patches/shadps4-fill-shader-clear-fix.patch) applied:

```bash
git clone -b shadps4-edition https://github.com/hachi23/unicorn_overlord_pc.git
git -C unicorn_overlord_pc apply "<path-to-this-repo>/patches/shadps4-fill-shader-clear-fix.patch"
```

### 3. Native Rust launcher

```powershell
cd launcher-rs
cargo test
cargo build --release
Copy-Item .\target\release\uo-eu-launcher.exe ..\UO-EU-Launcher.exe -Force
```

The launcher embeds its UI, images and fonts with `include_bytes!` from `launcher-rs/assets/`; rebuild the binary after changing them. `build.rs` compiles `assets/icon/launcher.rc` with the Windows SDK `rc.exe` (found automatically, or set `RC=...`) and links the icon + version info into the EXE without extra Cargo crates. The original **Unicorn Crown** icon is generated by `assets/icon/make_icon.py` from `launcher_icon.svg` (headless Edge + Pillow); regenerate it with `python assets/icon/make_icon.py`. The logo, key art, character renders and screenshots come from the official Unicorn Overlord site and are credited in `launcher-rs/assets/SOURCES.md`. The frozen helper in `runner/` is built from `upstream/run.py` + `upstream/scripts` using PyInstaller 6.22.3 and ships already built in the portable release.

### Standalone PKG script

`scripts/prepare-game.ps1` (wrapped by `Prepare-Game.cmd`) uses the same bundled Orbis CLI as the launcher:

```powershell
.\scripts\prepare-game.ps1 -Help
.\scripts\prepare-game.ps1 -BasePkg "D:\PKG\base.pkg" -UpdatePkg "D:\PKG\update.pkg" -CheckOnly
.\scripts\prepare-game.ps1 -BasePkg "D:\PKG\base.pkg" -UpdatePkg "D:\PKG\update.pkg"
```

With no parameters it prompts for the base PKG, update PKG and output folder (default `<root>\launcher\data\game\CUSA35792-base`). On success it verifies the merged `eboot.bin` hash and updates `launcher\data\state.json`.

### Verification at a glance

| Check | Result |
| --- | --- |
| EU map validation | 128/128 sites unique, 33/33 relations, 3/3 globals, 41/41 ranges; **PASS** |
| Import check (EU + CUSA36381) | **0 missing** ? 160 HLE symbols |
| Native build smoke tests | `test_build` ? `build: ok`; `pad-map-test` ? PASS; platform test ? ok |
| Session 10 native tests | `upstream/out/vwport.exe` **12,173,824 bytes**, SHA-256 `c448a804…b31838a23`; `tests/test_pad.c` compiled with `-Werror` and **PASS** (virtual left-stick menu hold/cancel/decay, wheel, button icons, keyboard icon bar toggle) |
| Upstream Python suite | **245 tests** ? only the 2 known Windows symlink-privilege `WinError 1314` errors, 31 skipped |
| Rust launcher | `cargo test` **9/9** (18-setting schema); release build 0.3.1 → **8,516,608 bytes**, SHA-256 `40a1abba…e57d6784`; embedded icon + version info verified; UI pages (Play, Setup, Settings, Controls, About) captured and visually checked; `keyboard_hud` toggle shown in Settings |
| Start-menu mouse + keyboard icons | Focused 1632×918 title run: 100-point mouse flick moved New Game → Load Game → Library → System → Exit Game during the 600 ms virtual stick hold; equal reverse travel cancels the hold in unit tests; focus recentre warps suppressed; timed keyboard icon bar visible on title; real F1/F2 keys toggle the keycap legend and icon bar |
| Built-in PKG extraction | Real base v1.00 + update v1.05 PKGs: 53 files / **7,396,616,846 bytes**, merged `eboot.bin` SHA-256 matches, progress lines emitted, invalid inputs refused, Orbis failure cleans partial output; cancel/cleanup logic unit-tested |
| RecompLauncher prepare | Schema **0 errors**; first run extracts + validates and exits 0; second run prints `progress 1 Already built` and exits 0; wrong inputs report `wrong-input game/update ?` |
| Standalone script | `-Help`, `-CheckOnly`, bad header and non-empty output checks pass; full extract+merge with the bundled Orbis CLI succeeded from the portable copy |
| Portable release test | Passed from an external temp copy with **Python and MSYS2 removed from `PATH`**: standalone script + bundled Orbis extraction, `progress 1 Already built`, native glass GUI screenshot, native autolaunch and shadPS4 fallback autolaunch from the temp package, clean stop, **0 leftover vwport/runner processes** |
| Release hygiene | **1,593 files · 326,080,368 bytes (~310.97 MB)**; forbidden game-data/test/cache/log files: **0**; Orbis + licenses, Rust notices/licenses, OFL fonts, art sources and new launcher icon included |

## Troubleshooting

| Problem | What to do |
| --- | --- |
| **Folder validation fails** | Use the merged Europe `CUSA35792` **v01.05** folder. Verify `sce_sys\param.sfo` reports `CUSA35792`, `01.05`, and `eboot.bin` matches the hash above. Other regions and modified executables are refused. |
| **PKG extraction fails** | Check the status line and live log in **Extract PKGs**. The base must be the original Europe CUSA35792 **v1.00** PKG and the update must be the matching Europe **v1.05** full-file update. The output folder must be new or empty, and about 9 GB free is required. Use `Prepare-Game.cmd -CheckOnly` (or `scripts\\prepare-game.ps1 -CheckOnly -BasePkg … -UpdatePkg …`) to validate inputs without extracting. |
| **"Cannot create 6080 MiB of guest memory / too little free memory"** | The PS4 guest reservation needs enough free RAM plus Windows pagefile commit headroom. Close memory-heavy apps, or increase the Windows paging file/commit limit, then relaunch. |
| **Battle performance is lower than expected** | Confirm you are on the native renderer. Use Borderless 1920×1080, `720p` render resolution, FSR 1 off, VSync on, and close GPU-heavy background apps. Update your graphics driver. |
| **White bloom/dome on the prologue** | You are likely on the old shadPS4 HLE path. Use the native renderer (default), or the bundled fixed shadPS4 fallback. Do not set `VW_FILL_SHADER_CLEAR=1` — that re-enables the faulty diagnostic path. |
| **Mouse menu selection feels fast/slow** | Menu mouse travel pushes a virtual left stick. Tunables in `vw.ini` or environment: `VW_MENU_MOUSE_THRESHOLD` (points per stick step; default 24 at 918-high, clamped 4–80), `VW_MENU_REPEAT_MS` (how long each step holds the stick; default 150 ms, clamped 20–500), `VW_MENU_WHEEL_REPEAT_MS` (70). Set `VW_MOUSE_CAPTURE=0` only if you want the old edge-limited pointer behavior. |
| **No keyboard icons in the HUD** | Make a keyboard/mouse movement or press a mapped key so keyboard/mouse is the last active device, and toggle **F2** (or Settings → Keyboard icon bar / `keyboard_hud=1`). The bar hides automatically when a controller was the last input. |
| **Controller does not respond** | Use a controller SDL3 recognizes as an Xbox or DualShock 4 layout; reconnect after launch. Set **Button icons** to Auto, Xbox, PlayStation or Nintendo. Physical hardware compatibility is still awaiting wider testing. |
| **Where did the game crash?** | Check `launcher\\data\\logs\\` and `launcher\\data\\run\\logs\\last_run.log`, or open the **Logs** page in the launcher. For a headless RecompLauncher-style launch, run `UO-EU-Launcher.exe --game "<dump>" --autolaunch`; add `--base-pkg=<base.pkg> --update-pkg=<update.pkg>` to extract and launch in one go. |
| **I want a fully self-contained launcher** | The shipped launcher is a native Rust desktop app (eframe/egui + image); the frozen upstream helper embeds Python because the upstream preparation pipeline is Python. No external Python installation is needed, but the game runtime toolchain is not 100% Rust. |

## Known limitations

- **60 FPS is not reached** in the saved tutorial battle on Intel Iris Xe (best steady average ~43.8–45.3 FPS at 720p bilinear). Title and dialogue scenes are much lighter (~58–60 FPS). Results on other GPUs will vary.
- **No FSR 3.1 Frame Generation** — missing motion-vector/depth/UI-mask/swapchain inputs in this 2D renderer; see the note above.
- **Menu mouse navigation is a virtual left-stick push**, not direct hover/hit-testing; the battle-map glove cursor is direct. Start/title menu movement, reversal, focus safety and the keyboard icon bar were verified in the native runtime.
- **Keyboard icons are an overlay** (in-game keycap bar + F1 keycap legend) rather than keyboard sprites baked into the game's controller prompt atlas; controller players still see the game's PlayStation/Xbox/Nintendo prompt sprites. **The shadPS4 fallback binary was not rebuilt** with these mouse/HUD changes.
- **EU text-language switching is unavailable** (`text_language=false`). The EU dump ships English, French, Italian, German and Spanish; the Asia text-language slots belong to `CUSA36381`.
- **Physical controller hardware and audible audio quality remain unverified** on the build machine. WASAPI initialization and keyboard/mouse + scripted input were verified.
- **Coverage is limited to the verified flow** — prologue, story scenes, tutorial battle, Stage Menu, manual save slot 01, restart and Load Game. The whole campaign has not been exhaustively played end-to-end.
- **Helper transparency** — `UO-EU-Launcher.exe` is a native Rust desktop app (eframe/egui + image), while `runner\uo-runner.exe` is a frozen copy of the upstream Python preparation/launch pipeline. Pillow is not bundled, so the optional game-save icon conversion to a window icon is skipped.
- **Official artwork in the launcher** — the key art, logo, character renders and screenshots embedded in the launcher and README are official promotional materials from `unicornoverlord.atlus.com`, © ATLUS / SEGA, included to present this unofficial fan port; they are not covered by this project's GPL license.
- **RecompLauncher one-click install** requires publishing a release ZIP and listing the project; local import works now.
- **Dump and region lock** — only Europe `CUSA35792` v01.05 is accepted by this release. Do not use the Asia `CUSA36381` dump as your game folder.

## Credits & acknowledgements

### Game

- **Unicorn Overlord** — developed by **VanillaWare**, published by **ATLUS** and **SEGA**. © ATLUS / © SEGA. All game content, artwork, characters, music and trademarks belong to their respective owners. No game executable or game data is included; official promotional artwork, logo, character renders and screenshots from [unicornoverlord.atlus.com](https://unicornoverlord.atlus.com/) are included for the launcher and README presentation under their respective owners' rights.

### Base PC port

- **[hachi23/unicorn_overlord_pc](https://github.com/hachi23/unicorn_overlord_pc)** — upstream Unicorn Overlord PC port (v1.8.0, `55dc923`): preparation pipeline, PS4 runtime services, native Vulkan renderer, settings/input framework, overlay, `shadps4-edition` branch, packaging scripts and tests. Licensed **GPL-2.0-or-later**.
- **[Rinkarious/unicorn_overlord_ps4-eu-pc](https://github.com/Rinkarious/unicorn_overlord_ps4-eu-pc)** — the base fork used for this Europe project.

### Emulation, graphics & tooling

- **[shadPS4](https://github.com/shadps4-emu/shadPS4)** contributors — the vendored `video_core`, `shader_recompiler` and PS4 GnmDriver/VideoOut components at commit `b4e7ae776071ceb1dd35004577a8719481e1d258` used by the fixed fallback renderer. Licensed **GPL-2.0-or-later**.
- **AMD GPUOpen / FidelityFX** — spatial **FSR 1 (EASU)** and **RCAS/CAS** integrated in the runtime presenter, and the official FSR 3.1 documentation used to evaluate and reject an invalid frame-generation integration. FSR 3.1 Frame Generation is not included.
- **[elripalda/RecompLauncher](https://github.com/elripalda/RecompLauncher)** — RecompLauncher manifest schema, developer documentation and Easy Setup workflow. RecompLauncher is **GPL-3.0**; its manifest schema and conventions were used as a reference, not bundled as a binary.
- **[saulob/dragons-crown-pro-pc](https://github.com/saulob/dragons-crown-pro-pc)** — architecture and engineering reference. Its source showed that a sibling Vanillaware PC port uses native x86-64 game code plus a shadPS4-derived video core, and its per-build identity/capability-gating discipline informed the EU workflow. No Dragon's Crown Pro code, byte patterns, tables or assets were copied. Licensed **GPL-2.0-or-later**.
- **[Antti/orbis](https://github.com/Antti/orbis)** contributors — Orbis CLI v0.6.0 (MIT OR Apache-2.0), bundled in `third_party/orbis/orbis.exe` (repo) and `tools/orbis/orbis.exe` (release) and used by the launcher and `prepare-game.ps1` to extract, merge and validate your own PS4 packages.
- **Native launcher libraries** — [eframe / egui](https://github.com/emilk/egui) 0.38 and the [image](https://github.com/image-rs/image) crate 0.25 (MIT OR Apache-2.0), plus egui's transitive Rust dependencies. Dependency notices are under `licenses/launcher-rust/` in the release.
- **Fonts** — **Cinzel Decorative** and **Barlow** from Google Fonts, licensed under the **SIL Open Font License 1.1**; license texts are embedded in `launcher-rs/assets/fonts/` and `licenses/launcher-rust/fonts/`.
- **Official Unicorn Overlord artwork** — logo, hero key art, character renders and screenshots downloaded from the official ATLUS site `unicornoverlord.atlus.com` for launcher/README presentation (© ATLUS / SEGA; see `launcher-rs/assets/SOURCES.md`).
- **SDL3**, **FFmpeg**, **Vulkan Loader**, **Dear ImGui**, **FreeType**, **Cairo**, **Pango**, **HarfBuzz**, **libpng/JPEG/WebP**, **zlib**, **Zstandard**, **OpenSSL**, **libffi**, **Tcl/Tk**, **Expat** and other bundled MSYS2 CLANG64 libraries — credited with their license texts under `licenses/dlls/` and `licenses/python-runtime/` in the release.
- **LibAtrac9**, **Python**, **PyInstaller**, **LLVM/Clang**, **MSYS2**, **CMake**, **Ninja** and the **Rust** standard library — build and embedded-runtime components acknowledged in the source tree and license notices.

### Project-specific Europe work

- **Europe CUSA35792 v01.05 support** — EU build profile, reproducible CUSA36381 v01.04 → CUSA35792 v01.05 address map (128 unique sites, 33 relations, 3 globals, 41 ranges) and verified native hooks.
- **Native input & UI experience** — virtual left-stick mouse navigation on the start menu (proportional hold, exact reversal, unbounded pointer capture), direct battle-map glove cursor, F1 keycap legend, in-game keyboard icon bar (F2), active-device prompt switching, capture-warp suppression, focus-loss cleanup and input remapping compatibility.
- **Native Rust launcher, icon, PKG installer & release** — native eframe/egui glass desktop UI with embedded official artwork, generated Unicorn Crown icon/EXE resources and OFL fonts, built-in base/update PKG extraction and merge (plus `Prepare-Game.cmd`), game identity validation, 18-setting persistence, launch/stop/logs pages, portable packaging and RecompLauncher setup-step integration.
- **Fallback correctness** — root-cause investigation and targeted `FillShaderClear` HLE fallback for the Europe white-dome/bloom artifact.

Special thanks to the PS4 homebrew, preservation and recompilation communities whose open tooling and documentation made this work possible.

## License & legal

- Original project code and modifications are licensed under **GNU General Public License v2.0 or later** (`GPL-2.0-or-later`). See [`upstream/LICENSE`](upstream/LICENSE) and `licenses/upstream-GPL-2.0.txt` in the release.
- Bundled library and embedded-runtime license notices are in the release `licenses/` directory and listed in `THIRD-PARTY-DLLS.txt`.
- **No game data is provided or licensed here.** You must use your own legally dumped copy of Unicorn Overlord for Europe. Do not upload, share or redistribute PKG files, extracted game data, CPK archives or saves.
- This is an unofficial, non-commercial fan project and is not affiliated with or endorsed by ATLUS, SEGA, Vanillaware, Sony Interactive Entertainment, AMD, shadPS4 or the upstream port authors.

<p align="center"><sub>Full technical history, evidence logs and session notes: <a href="docs/EU_CUSA35792.md">docs/EU_CUSA35792.md</a></sub></p>
