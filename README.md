<div align="center">
  <img src="docs/assets/banner.webp" alt="Unicorn Overlord Europe PC Port — native EU runtime, mouse and keyboard, Rust launcher" width="100%">
</div>

<h1 align="center">Unicorn Overlord — Europe PC Port</h1>

<p align="center"><strong>A native Windows port and polished Rust launcher for the Europe PS4 release of Unicorn Overlord (CUSA35792 v01.05).</strong></p>

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-1f6feb?style=flat-square&logo=windows11&logoColor=white" alt="Platform: Windows 10/11 x64">
  <img src="https://img.shields.io/badge/game-CUSA35792%20v01.05-9a6b1f?style=flat-square" alt="Game: CUSA35792 v01.05">
  <img src="https://img.shields.io/badge/launcher-Rust%20std--only-dea584?style=flat-square&logo=rust&logoColor=white" alt="Launcher: Rust std-only">
  <img src="https://img.shields.io/badge/GPU-Vulkan%201.3-5a45c9?style=flat-square&logo=vulkan&logoColor=white" alt="GPU: Vulkan 1.3">
  <img src="https://img.shields.io/badge/license-GPL--2.0--or--later-2f7d4a?style=flat-square" alt="License: GPL-2.0-or-later">
</p>

<p align="center">
  <a href="#highlights">Highlights</a> ·
  <a href="#screenshots">Screenshots</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#recomplancher-setup">RecompLauncher</a> ·
  <a href="#graphics--performance">Performance</a> ·
  <a href="#input--controls">Controls</a> ·
  <a href="#settings">Settings</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#build-from-source">Build</a> ·
  <a href="#credits--acknowledgements">Credits</a>
</p>

> [!IMPORTANT]
> **Unofficial fan project — no game data is included.** You must own the game and supply your own extracted, merged **Europe `CUSA35792` v01.05** dump. This project is not affiliated with or endorsed by ATLUS, SEGA, Vanillaware, Sony Interactive Entertainment, AMD or the upstream authors. Do not redistribute game files with this port.

## Highlights

- **Native Europe runtime** — a verified, reproducible address map from the exact **CUSA36381 v01.04** reference to **CUSA35792 v01.05** enables the native renderer and PC features on the Europe build. No blind offset deltas and no CUSA36381-only assumptions.
- **Fully usable PC controls** — native keyboard and mouse input, an **F1** keyboard legend, direct mouse-driven battle-map cursor, mouse/wheel menu navigation, controller support through SDL3, and input-aware button prompts.
- **Real in-game PC options** — internal render resolutions from **720p to 4K**, aspect-ratio modes, spatial **FSR 1**, **RCAS/CAS** sharpening, **Anime4K**, VSync, FPS limit, button icons and 11 PC rows inside the game's own Options screen.
- **Save and Load verified** — manual save to slot 01, restart, **Load Game**, and restoration of the saved tutorial-battle state were exercised at 1632×918 and 1920×1080 borderless.
- **Proper Rust launcher** — `UO-EU-Launcher.exe` is a self-contained, standard-library-only Rust application with an embedded heraldic UI, SHA-256 game validation, persistent settings, launch/stop control and live logs. **No host Python or MSYS2 is required.**
- **Fixed fallback renderer** — the shadPS4-edition build is preserved as a selectable fallback with the EU **white-dome / `FillShaderClear`** rendering bug disabled.
- **RecompLauncher-ready** — `recomplauncher.json` validates against the official Draft-07 schema and supports local import plus headless `--autolaunch`.

| | |
| --- | --- |
| **Target** | Unicorn Overlord — Europe, `CUSA35792`, merged **v01.05** (`eboot.bin` SHA-256 `ddb096891afa19a92f58b4ce4acb63cda7e6b7c71390a24ef214bb4cfbe2d02f`) |
| **Default runtime** | Native EU `upstream\out\vwport.exe` — 12,121,088 bytes, RelWithDebInfo `-O2 -g`, no LTO |
| **Fallback runtime** | Fixed shadPS4-edition `reference\uo-shadps4-edition\out\vwport.exe` — 8,210,944 bytes |
| **Launcher** | `UO-EU-Launcher.exe` — 488,960 bytes, pure Rust (`std` only), embedded UI |
| **Preparation helper** | `runner\uo-runner.exe` — frozen upstream Python pipeline with embedded runtime; no host Python needed |
| **Recommended preset** | Native renderer · `720p` internal render · bilinear upscale (FSR 1 off) · RCAS on · 1920×1080 borderless · VSync on |
| **Tested on** | Windows 11 x64 · Intel Core i5-1235U · 16 GB RAM · Intel Iris Xe Graphics · Vulkan 1.3.280 |
| **Clean release** | 1,362 files · 313,948,850 bytes (~299.4 MB) · **no game data, saves, tests, logs or caches** |

## Screenshots

<table>
  <tr>
    <td width="58%" valign="top">
      <a href="docs/assets/launcher.webp"><img src="docs/assets/launcher.webp" alt="Rust launcher with game validation and runtime settings" width="100%"></a><br>
      <sub><b>Rust launcher</b> — build validation, launch controls and persistent runtime configuration.</sub>
    </td>
    <td width="42%" valign="top">
      <a href="docs/assets/battle.webp"><img src="docs/assets/battle.webp" alt="Tutorial battle in the native Europe runtime" width="100%"></a><br>
      <sub><b>Tutorial battle</b> — native 1920×1080 capture with maps, units, HUD and tutorial prompt.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/prologue.webp"><img src="docs/assets/prologue.webp" alt="Prologue garden scene in the rain" width="100%"></a><br>
      <sub><b>Prologue</b> — rainy courtyard scene rendered cleanly without the old bloom artifact.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/stage-menu.webp"><img src="docs/assets/stage-menu.webp" alt="Stage Menu opened over the battle map" width="100%"></a><br>
      <sub><b>Stage Menu</b> — unit overview, conversations, system, stage controls and Save.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/save-slot.webp"><img src="docs/assets/save-slot.webp" alt="Manual save slot 01 populated with Prologue stage data" width="100%"></a><br>
      <sub><b>Manual save</b> — slot 01 written and shown populated after confirmation.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/controls-legend.webp"><img src="docs/assets/controls-legend.webp" alt="F1 keyboard and mouse control legend overlay on the title screen" width="100%"></a><br>
      <sub><b>F1 control legend</b> — complete keyboard and mouse reference, overlaid in game.</sub>
    </td>
  </tr>
</table>

<details>
<summary><b>More screenshots</b> — title screen, Load Game menu, 720p default preset and responsive launcher</summary>
<br>
<table>
  <tr>
    <td width="50%" valign="top"><a href="docs/assets/title.webp"><img src="docs/assets/title.webp" alt="Title screen with Load Game selected" width="100%"></a><br><sub>Title screen with a save present.</sub></td>
    <td width="50%" valign="top"><a href="docs/assets/load-game.webp"><img src="docs/assets/load-game.webp" alt="Load Game selected on the title screen" width="100%"></a><br><sub>Load Game flow after restarting the runtime.</sub></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><a href="docs/assets/battle-default.webp"><img src="docs/assets/battle-default.webp" alt="Tutorial battle using the 720p bilinear default preset" width="100%"></a><br><sub>Final 720p bilinear default preset during the benchmark confirmation capture.</sub></td>
    <td width="50%" valign="top"><a href="docs/assets/launcher-mobile.webp"><img src="docs/assets/launcher-mobile.webp" alt="Responsive launcher layout at mobile width" width="100%"></a><br><sub>Responsive launcher layout at 390 px width.</sub></td>
  </tr>
</table>
</details>

## Quick start

### What you need

| Requirement | Details |
| --- | --- |
| **OS** | Windows 10 x64 (1903+) or Windows 11 |
| **GPU** | A Vulkan 1.3 capable GPU and current driver. Tested on **Intel Iris Xe**; the native renderer requires the standard modern Vulkan features listed in the upstream README. |
| **Game dump** | Your own **Europe CUSA35792** base package (`v1.00`) and update package (`v1.05`), extracted and merged into one folder (~7.4 GB). |
| **Release** | The clean `UnicornOverlordEU-portable` package (~300 MB). In the development workspace it lives at `dist\UnicornOverlordEU-portable\`. |
| **Host tools** | **None** for the portable release — Python and MSYS2 are not needed. `orbis` CLI is only needed once to extract/merge your own PKGs. |

### 1. Prepare your Europe dump (once)

Use [Antti/orbis](https://github.com/Antti/orbis) v0.6.0 (not bundled) on your own legally obtained packages:

```powershell
orbis extract "Unicorn.Overlord_CUSA35792_v1.00_[11.00]_OPOISSO893.pkg" --output "dump\CUSA35792-base"
orbis verify  "Unicorn.Overlord_CUSA35792_v1.05_BACKPORT_[5.05-6.72-7.xx-9.00-11.00]_OPOISSO893.pkg" --integrity
orbis install "Unicorn.Overlord_CUSA35792_v1.05_BACKPORT_[5.05-6.72-7.xx-9.00-11.00]_OPOISSO893.pkg" --base "dump\CUSA35792-base" --merge
orbis status  --base "dump\CUSA35792-base"
```

The extracted folder should contain 53 files / 7,396,616,846 bytes after merging. `sce_sys/license.info` is skipped during extraction (no key slot 2) and is not required by the port.

Expected identity:

| Field | Value |
| --- | --- |
| Title ID | `CUSA35792` |
| Region | Europe (`EP0177-CUSA35792_00-UNICORNOVERLORD0`) |
| APP_VER / master version | `01.05` / `01.00` |
| `eboot.bin` | 23,387,464 bytes · SHA-256 `ddb096891afa19a92f58b4ce4acb63cda7e6b7c71390a24ef214bb4cfbe2d02f` |

Other regions, unmerged dumps or modified `eboot.bin` files are intentionally refused with a clear validation error.

### 2. Launch

```powershell
cd "path\to\UnicornOverlordEU-portable"
.\UO-EU-Launcher.exe
# or:
.\Launcher.cmd
```

1. **Game build** → enter or pick your merged `CUSA35792` v01.05 folder → **Validate folder** → **Use this folder**.
2. **Play** → **Launch game**. The **native EU runtime** is selected by default; **Stop game** ends it cleanly.
3. For the best Iris Xe battle performance, set **Display mode = Borderless**, **Render resolution = 720p**, **FSR 1 = Off**, **VSync = On** (the RecompLauncher preset already uses these).
4. If you need the preserved fallback, choose **Settings → Renderer → shadPS4 fallback (white-dome fix)**. Renderer changes apply on the next launch.

The launcher is a desktop app rendered in an Edge/Chrome app window (or your default browser) on `127.0.0.1`. No CDN, web fonts or remote assets are loaded. Settings are saved to `launcher\data\vw.ini`, logs to `launcher\data\logs\`, and game saves under `launcher\data\run\user\savedata\`.

### Release layout

```text
UnicornOverlordEU-portable/
├─ UO-EU-Launcher.exe              Rust launcher (pure std, embedded UI)
├─ Launcher.cmd                    Convenience launcher
├─ runner/
│  ├─ uo-runner.exe                Frozen upstream preparation/launch helper
│  └─ _internal/                   Embedded runtime for the helper
├─ upstream/out/
│  ├─ vwport.exe                   Default native EU runtime
│  └─ *.dll                        Bundled CLANG64 runtime libraries
├─ reference/uo-shadps4-edition/out/
│  ├─ vwport.exe                   Fixed shadPS4 fallback runtime
│  └─ *.dll                        Bundled runtime libraries
├─ recomplauncher.json             RecompLauncher Easy Setup manifest
├─ licenses/                       Upstream, DLL and embedded-runtime notices
├─ PACKAGE-INFO.txt                Build time, hashes, runtime identities
├─ THIRD-PARTY-DLLS.txt            Every bundled DLL with hash and package
├─ README.md                       Portable-package notes
└─ docs/EU_CUSA35792.md            Full technical and verification log
```

**Not included:** game packages, dumps, CPK files, saves, tests, logs, evidence, caches, staging files or the previous Python launcher.

## RecompLauncher setup

[RecompLauncher](https://github.com/elripalda/RecompLauncher) is an open-source launcher for recompilation and PC-port projects. The release root contains a **schema-validated** [`recomplauncher.json`](recomplauncher.json) manifest.

| Manifest field | Value |
| --- | --- |
| Game input | Folder input, checked for `eboot.bin` + title ID `CUSA35792` |
| Start command | `UO-EU-Launcher.exe --game {input:game} --state-dir {data} --autolaunch` |
| Configuration | `{data}/vw.ini`, with the 17 real runtime settings and 720p/bilinear/borderless defaults |
| Saves | `{data}/run/user/savedata` |
| Actions | Open saves/log folders, plus standard RecompLauncher settings mapping |
| Schema check | Official Draft-07 schema: **0 errors** · local import and headless autolaunch verified |

**What works locally today:** add the extracted package folder as a local build/import in RecompLauncher; it can launch the port using the manifest and bundled runtimes.

**What remains for public one-click setup:**

1. Publish the package as a ZIP with `recomplauncher.json` at the archive root (for example `UnicornOverlordEU-v0.2.0-Windows-x64.zip`) to a real release host.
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
| Menus | `W A S D`, arrows, mouse movement (pointer-directed D-pad pulses), wheel | D-pad / left stick |
| Cross / confirm | `Space` or left click | Xbox `A` / DualShock 4 Cross |
| Circle / cancel | `Left Shift` or right click | Xbox `B` / DualShock 4 Circle |
| Square / Triangle | `E` / `Q` | Xbox `X` / `Y` · DualShock Square / Triangle |
| L1 / R1 | `1` / `3` | LB / RB · L1 / R1 |
| L2 / R2 | `R` / `F` | Triggers |
| L3 / R3 | `Z` / `C` | Stick clicks |
| D-pad | `I J K L` | D-pad |
| Options | `Enter` | Xbox Menu / DualShock Options |
| Touchpad | `Tab` (left) / `Backspace` (right) | Xbox Back / DualShock touchpad |
| Keyboard legend | `F1` toggles the on-screen key table | — |
| Runtime overlay | `Insert` | `R3 + L2` |

- **Battle map:** the game's own glove cursor follows the mouse directly; left click selects or targets.
- **Menus:** mouse movement and wheel notches are translated into **pointer-directed D-pad pulses**. This is not absolute hover/hit-testing — the game's menu code was not given a generic direct hit-test hook. Reversing mouse direction clears queued residual movement so equal down/up movement returns to the same item.
- **Prompts:** button icons can follow the last active device (**Auto**) or be forced to **PlayStation**, **Xbox** or **Nintendo**. Keyboard/mouse input shows Xbox-letter sprites because the game has no keyboard sprite set; **F1** shows the full keyboard/mouse legend.
- **Focus safety:** losing focus or opening the overlay clears held input state. Controller input is implemented through SDL3 (Xbox and DualShock mappings, hotplug/reconnect, remapping via `key_map`/`pad_map`). Physical Xbox and DualShock 4 hardware and audible audio quality were not available on the test machine and remain unverified by hardware testing.

## Settings

The Rust launcher exposes **17 real runtime settings**. Changes marked **Live** apply on the next frame; **Restart** options are read at launch and require stopping/relaunching the game.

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
    D["Your merged EU dump<br/>CUSA35792 v01.05"] --> L["Rust launcher<br/>UO-EU-Launcher.exe"]
    L -->|"SFO + eboot SHA-256"| V{"Identity valid?"}
    V -->|"No"| E["Clear error + log"]
    V -->|"Yes"| H["Frozen upstream helper<br/>runner/uo-runner.exe"]
    H --> N["Native EU runtime<br/>upstream/out/vwport.exe"]
    H -.->|"renderer=shadps4"| S["Fixed shadPS4 fallback<br/>reference/.../vwport.exe"]
    N --> VK["Vulkan 1.3 presenter<br/>FSR 1 / RCAS / Anime4K"]
    S --> VK
    N --> I["SDL3 input + ImGui overlay<br/>mouse, keyboard, gamepads"]
    L --> C["vw.ini · logs · saves"]
```

### Runtime layers

1. **Preparation (upstream scripts, run through the frozen helper):** reads `eboot.bin`, applies relocations, links bundled system modules (`libc`, `Fios2`, `NpToolkit2`, `NpCppWebApi`, `JobManager`) into the prepared image.
2. **Loader (`src/probe.c`):** maps the prepared image, applies small per-build patches, and enters the original game code. On Europe `CUSA35792` it reports **0 missing imports**, **160 HLE symbols**, **29 graphics entries hooked**, 11 PC Options rows, Exit Game entries, the mouse hook and 25 button-icon groups.
3. **Runtime (`src/runtime_*.c`):** PS4 services used by the game — threads, memory, files, audio, video decoding, controllers, saves, PSN stand-ins, and input/mouse handling.
4. **Native renderer (`src/native_*.c`, `gpu/platform/`):** hooks the game's statically linked Gnmx graphics calls and draws with Vulkan. GPU shaders are translated to SPIR-V from your executable at first start; there is no full GPU emulation on this path.
5. **Fallback renderer (`patches/shadps4-fill-shader-clear-fix.patch`):** vendored shadPS4 video core from upstream's `shadps4-edition` branch, used only if selected. The patch disables the `FillShaderClear` HLE fast path by default because the EU additive glow target accumulated to white.
6. **Rust launcher (`launcher-rs/`):** `std`-only Rust binary; validates the game build, manages settings and launches/stops the frozen helper. The helper embeds the upstream Python runtime with PyInstaller, so the end user does not need Python installed.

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
| `launcher-rs/` | Pure-Rust launcher crate (`std` only) and unit tests |
| `launcher/web/` | Embedded heraldic launcher UI (`index.html`, `style.css`, `app.js`), shared with the Rust binary |
| `launcher/tests/` | Optional real-Edge UI QA script (`ui_smoke.mjs`, Node 22+) |
| `recomplauncher.json` | Schema-validated RecompLauncher manifest |
| `upstream/tools/re/` | EU map builder, validator, JSON map and tests |
| `docs/EU_CUSA35792.md` | Complete session-by-session technical log and verification evidence |
| `docs/DCP_REFERENCE_REVIEW.md` | Source-level review of the Dragon's Crown Pro PC architecture and transferable ideas |
| `docs/assets/` | Compressed images used by this README |

Build outputs such as `dist/UnicornOverlordEU-portable/`, `runner/`, `upstream/out/` and local verification captures under `docs/evidence/`, `logs/` and `dump/` are intentionally **not tracked in Git**. The repository contains source, mapping data, tests, documentation and README images only — never game files or saves.

## Build from source

### Prerequisites

- **Windows / MSYS2 CLANG64** for the C/C++ native runtime: Clang, CMake, Ninja, pkg-config, Vulkan headers/loader, SDL3, FFmpeg, nasm, glslang.
- **Rust + Cargo** for `launcher-rs` (the crate has no third-party Rust dependencies).
- **Python 3.10+** for upstream preparation scripts, tests and map tooling; **PyInstaller 6.22.3** only when rebuilding the frozen helper.
- **Orbis CLI v0.6.0** only for extracting/merging your own PS4 packages.
- **Node 22+** (optional) for the real-Edge UI QA script.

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

### 3. Rust launcher

```powershell
cd launcher-rs
cargo test
cargo build --release
Copy-Item .\target\release\uo-eu-launcher.exe ..\UO-EU-Launcher.exe -Force
```

The launcher has an embedded copy of `launcher/web/`; rebuild the binary after changing the UI. The frozen helper in `runner/` is built from `upstream/run.py` + `upstream/scripts` using PyInstaller 6.22.3 and is shipped already built in the portable release.

### Verification at a glance

| Check | Result |
| --- | --- |
| EU map validation | 128/128 sites unique, 33/33 relations, 3/3 globals, 41/41 ranges; **PASS** |
| Import check (EU + CUSA36381) | **0 missing** · 160 HLE symbols |
| Native build smoke tests | `test_build` → `build: ok`; `pad-map-test` → PASS; platform test → ok |
| Upstream Python suite | **245 tests** — only the 2 known Windows symlink-privilege `WinError 1314` errors, 31 skipped |
| Rust launcher | `cargo test` **5/5**; release build success |
| Real-Edge launcher UI QA | **46 PASS / 0 FAIL**, 13 screenshots, keyboard focus and responsive checks |
| Launcher API/security checks | **7/7** raw checks pass; Host/Origin validation, body cap, JSON depth limit, settings persistence |
| Portable release test | Passed from an external temp copy with **Python and MSYS2 removed from `PATH`**; native and shadPS4 fallback launch + Stop, validation, settings, `--autolaunch` |
| Release hygiene | 1,362 files, 313,948,850 bytes; forbidden game-data/test/cache/log files: **0** |

## Troubleshooting

| Problem | What to do |
| --- | --- |
| **Folder validation fails** | Use the merged Europe `CUSA35792` **v01.05** folder. Verify `sce_sys\param.sfo` reports `CUSA35792`, `01.05`, and `eboot.bin` matches the hash above. Other regions and modified executables are refused. |
| **"Cannot create 6080 MiB of guest memory / too little free memory"** | The PS4 guest reservation needs enough free RAM plus Windows pagefile commit headroom. Close memory-heavy apps, or increase the Windows paging file/commit limit, then relaunch. |
| **Battle performance is lower than expected** | Confirm you are on the native renderer. Use Borderless 1920×1080, `720p` render resolution, FSR 1 off, VSync on, and close GPU-heavy background apps. Update your graphics driver. |
| **White bloom/dome on the prologue** | You are likely on the old shadPS4 HLE path. Use the native renderer (default), or the bundled fixed shadPS4 fallback. Do not set `VW_FILL_SHADER_CLEAR=1` — that re-enables the faulty diagnostic path. |
| **Mouse menu selection feels fast/slow** | Menu mouse movement is intentionally translated into D-pad pulses. Tunables: `VW_MENU_MOUSE_THRESHOLD` (points; default 14 at 918-high, clamped 4–80), `VW_MENU_REPEAT_MS` (80), `VW_MENU_WHEEL_REPEAT_MS` (70). |
| **Controller does not respond** | Use a controller SDL3 recognizes as an Xbox or DualShock 4 layout; reconnect after launch. Set **Button icons** to Auto, Xbox, PlayStation or Nintendo. Physical hardware compatibility is still awaiting wider testing. |
| **Where did the game crash?** | Check `launcher\data\logs\` and `launcher\data\run\logs\last_run.log`. For the portable launch, run `UO-EU-Launcher.exe --no-open --game "<dump>" --serve-seconds 30` for a headless API/log check. |
| **I want a fully self-contained launcher** | The launcher app is Rust-only; the frozen upstream helper embeds Python because the upstream preparation pipeline is Python. No external Python installation is needed, but the toolchain is not 100% Rust. |

## Known limitations

- **60 FPS is not reached** in the saved tutorial battle on Intel Iris Xe (best steady average ~43.8–45.3 FPS at 720p bilinear). Title and dialogue scenes are much lighter (~58–60 FPS). Results on other GPUs will vary.
- **No FSR 3.1 Frame Generation** — missing motion-vector/depth/UI-mask/swapchain inputs in this 2D renderer; see the note above.
- **Menu mouse navigation is pointer-directed D-pad movement**, not direct hover/hit-testing. The battle-map glove cursor is direct.
- **Keyboard/mouse prompts use Xbox-letter sprites** plus the F1 legend, because the game has no keyboard glyph set.
- **EU text-language switching is unavailable** (`text_language=false`). The EU dump ships English, French, Italian, German and Spanish; the Asia text-language slots belong to `CUSA36381`.
- **Physical controller hardware and audible audio quality remain unverified** on the build machine. WASAPI initialization and keyboard/mouse + scripted input were verified.
- **Coverage is limited to the verified flow** — prologue, story scenes, tutorial battle, Stage Menu, manual save slot 01, restart and Load Game. The whole campaign has not been exhaustively played end-to-end.
- **Helper transparency** — `UO-EU-Launcher.exe` is pure Rust, but `runner\uo-runner.exe` is a frozen copy of the upstream Python preparation/launch pipeline. Pillow is not bundled, so the optional game-save icon conversion to a window icon is skipped.
- **RecompLauncher one-click install** requires publishing a release ZIP and listing the project; local import works now.
- **Dump and region lock** — only Europe `CUSA35792` v01.05 is accepted by this release. Do not use the Asia `CUSA36381` dump as your game folder.

## Credits & acknowledgements

### Game

- **Unicorn Overlord** — developed by **Vanillaware**, published by **ATLUS** and **SEGA**. © ATLUS / © SEGA. All game content, artwork, characters, music and trademarks belong to their respective owners. This repository contains no game assets; screenshots are included solely to document the port's functionality.

### Base PC port

- **[hachi23/unicorn_overlord_pc](https://github.com/hachi23/unicorn_overlord_pc)** — upstream Unicorn Overlord PC port (v1.8.0, `55dc923`): preparation pipeline, PS4 runtime services, native Vulkan renderer, settings/input framework, overlay, `shadps4-edition` branch, packaging scripts and tests. Licensed **GPL-2.0-or-later**.
- **[Rinkarious/unicorn_overlord_ps4-eu-pc](https://github.com/Rinkarious/unicorn_overlord_ps4-eu-pc)** — the base fork used for this Europe project.

### Emulation, graphics & tooling

- **[shadPS4](https://github.com/shadps4-emu/shadPS4)** contributors — the vendored `video_core`, `shader_recompiler` and PS4 GnmDriver/VideoOut components at commit `b4e7ae776071ceb1dd35004577a8719481e1d258` used by the fixed fallback renderer. Licensed **GPL-2.0-or-later**.
- **AMD GPUOpen / FidelityFX** — spatial **FSR 1 (EASU)** and **RCAS/CAS** integrated in the runtime presenter, and the official FSR 3.1 documentation used to evaluate and reject an invalid frame-generation integration. FSR 3.1 Frame Generation is not included.
- **[elripalda/RecompLauncher](https://github.com/elripalda/RecompLauncher)** — RecompLauncher manifest schema, developer documentation and Easy Setup workflow. RecompLauncher is **GPL-3.0**; its manifest schema and conventions were used as a reference, not bundled as a binary.
- **[saulob/dragons-crown-pro-pc](https://github.com/saulob/dragons-crown-pro-pc)** — architecture and engineering reference. Its source showed that a sibling Vanillaware PC port uses native x86-64 game code plus a shadPS4-derived video core, and its per-build identity/capability-gating discipline informed the EU workflow. No Dragon's Crown Pro code, byte patterns, tables or assets were copied. Licensed **GPL-2.0-or-later**.
- **[Antti/orbis](https://github.com/Antti/orbis)** contributors — Orbis CLI v0.6.0, used offline to extract, verify and merge the user's own PS4 packages. Not bundled with the release.
- **SDL3**, **FFmpeg**, **Vulkan Loader**, **Dear ImGui**, **FreeType**, **Cairo**, **Pango**, **HarfBuzz**, **libpng/JPEG/WebP**, **zlib**, **Zstandard**, **OpenSSL**, **libffi**, **Tcl/Tk**, **Expat** and other bundled MSYS2 CLANG64 libraries — credited with their license texts under `licenses/dlls/` and `licenses/python-runtime/` in the release.
- **LibAtrac9**, **Python**, **PyInstaller**, **LLVM/Clang**, **MSYS2**, **CMake**, **Ninja** and the **Rust** standard library — build and embedded-runtime components acknowledged in the source tree and license notices.

### Project-specific Europe work

- **Europe CUSA35792 v01.05 support** — EU build profile, reproducible CUSA36381 v01.04 → CUSA35792 v01.05 address map (128 unique sites, 33 relations, 3 globals, 41 ranges) and verified native hooks.
- **Native input & UI experience** — F1 keyboard legend, mouse/wheel menu navigation, direct battle-map glove cursor, active-device prompt switching, focus-loss cleanup and input remapping compatibility.
- **Rust launcher & release** — pure-Rust standard-library launcher with embedded heraldic UI, game identity validation, 17-setting persistence, launch/stop/log streaming, API hardening, portable packaging and RecompLauncher integration.
- **Fallback correctness** — root-cause investigation and targeted `FillShaderClear` HLE fallback for the Europe white-dome/bloom artifact.

Special thanks to the PS4 homebrew, preservation and recompilation communities whose open tooling and documentation made this work possible.

## License & legal

- Original project code and modifications are licensed under **GNU General Public License v2.0 or later** (`GPL-2.0-or-later`). See [`upstream/LICENSE`](upstream/LICENSE) and `licenses/upstream-GPL-2.0.txt` in the release.
- Bundled library and embedded-runtime license notices are in the release `licenses/` directory and listed in `THIRD-PARTY-DLLS.txt`.
- **No game data is provided or licensed here.** You must use your own legally dumped copy of Unicorn Overlord for Europe. Do not upload, share or redistribute PKG files, extracted game data, CPK archives or saves.
- This is an unofficial, non-commercial fan project and is not affiliated with or endorsed by ATLUS, SEGA, Vanillaware, Sony Interactive Entertainment, AMD, shadPS4 or the upstream port authors.

<p align="center"><sub>Full technical history, evidence logs and session notes: <a href="docs/EU_CUSA35792.md">docs/EU_CUSA35792.md</a></sub></p>
