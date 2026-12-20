# Unicorn Overlord — Europe (CUSA35792) on the PC port: status, evidence, next steps

Date: 2026-12-20. Base: `Rinkarious/unicorn_overlord_ps4-eu-pc` (identical to `hachi23/unicorn_overlord_pc`
v1.8.0, commit `55dc923`, GPL-2.0-or-later), cloned to `upstream/`.

Everything below was run on this machine: Windows 11 (10.0.26300), Intel Core i5-1235U, 16 GB RAM,
**Intel Iris Xe Graphics** (Vulkan 1.3.280, driver 101.5542), Python 3.13.17.
The two original `.pkg` files were never modified. Nothing was committed or published.

## TL;DR

| Path | Result on the EU dump (`CUSA35792` v01.05) |
| --- | --- |
| Upstream preparation scripts (`prepare.py`, `link_libc.py`, `link_modules.py`, `content_profile.py`) | **Work** on the EU eboot (720 imports, entry `0x80`, libc `_init_env` verified RET) |
| **Native renderer** build (`upstream\out\vwport.exe`) | **Session 7 default — works on the EU dump**: rebuilt with the reproducible CUSA36381 v01.04 → CUSA35792 v01.05 map (128 unique sites, 33 relations, 3 globals, 41 ranges); `--check-imports` = 0 missing (160 HLE symbols), 29 graphics entries hooked, 1,728 shaders translated, 11 PC Options rows, Exit Game entries, battle-map mouse cursor, 25 button-icon groups. 12,074,496 B, SHA-256 `CF201F0CA3D1A81A0267C21F1F4F55A87FA91CCD882D291BAA0547367ABAE7C6` |
| **shadPS4-edition** build (preserved fallback) | `reference\uo-shadps4-edition\out\vwport.exe` — fixed white-dome Release + thin-LTO build, 8,210,944 B, SHA-256 `AB8B5B510BFF013E2A4FA86A65549426BF125D994BD336133E379FB9918314F7`; `--check-imports` = 0 missing / 327 HLE symbols; selectable via launcher `renderer=shadps4` or `--probe` |
| EU code-hook features | **Native EU build enables verified EU features**: render resolution (720p/900p/1800p/4K), aspect ratio (16:9/16:10/21:9/32:9), 11 PC in-game Options rows, button-icon switch, Exit Game entries, battle-map mouse cursor, in-engine gameplay toggles. **Not available**: text-language switch; direct generic menu hover/hit-testing (menus use pointer-directed D-pad pulses, battle map uses the native glove cursor) |

Only one source change was needed for the shadPS4-edition run: an EU `game_profiles.py` entry (link the
game's own three PSN system libraries; EU archive names) plus a unit test.

## 1. Supplied assets (untouched)

| File | Size (bytes) | Content ID |
| --- | --- | --- |
| `Unicorn.Overlord_CUSA35792_v1.00_[11.00]_OPOISSO893.pkg` | 6,303,776,768 | `EP0177-CUSA35792_00-UNICORNOVERLORD0` |
| `Unicorn.Overlord_CUSA35792_v1.05_BACKPORT_[5.05-6.72-7.xx-9.00-11.00]_OPOISSO893.pkg` | 1,100,414,976 | `EP0177-CUSA35792_00-UNICORNOVERLORD0` |

Both are PS4 packages (magic `7F 43 4E 54`), region **Europe** (`EP0177`, title `CUSA35792`).
Base: `app_version` 01.00, `package_version` 01.01, category `gd`, required system 10.50.
Update: `app_version` 01.05, `VERSION` (master) 01.00, category `gp`.

## 2. Extraction and merge (Orbis CLI v0.6.0, open source)

Tool: `Antti/orbis` v0.6.0 CLI (`tools/orbis/cli/orbis-cli-0.6.0-x86_64-pc-windows-msvc/orbis.exe`),
zip SHA-256 `9cc8f9e420a262b62a30f68ad5c5220b2641392ad81cd60c3beb1cbc59b075d0` (matches the release `SHA256SUMS`).
No passcode was used or needed (FPKG scheme).

```powershell
orbis extract "<v1.00 pkg>" -o "dump\CUSA35792-base"
#   Extracting metadata... Extracting filesystem...
#   warning: skipped sce_sys/license.info: no decryption key for slot 2
#   Incomplete: 50 files extracted; 1 entries skipped.       (license.info is not needed by the port)

orbis verify "<v1.05 pkg>" --integrity
#   Stored integrity passed: 29 SHA-256 digests and 16638 PFS HMACs.  Checked 45 files (1.1 GiB).

orbis install "<v1.05 pkg>" --base "dump\CUSA35792-base" --dry-run   # 01.00 -> 01.05, adds UnicornPatch.CPK, replaces eboot + CPKs + .prx
orbis install "<v1.05 pkg>" --base "dump\CUSA35792-base" --merge
#   Installed CUSA35792 version 01.05 to ...\dump\CUSA35792-base.
#   Previous installation is available with rollback --base dump\CUSA35792-base.
orbis status --base "dump\CUSA35792-base"    # base 01.00, active update 01.05, Mode: Merge
```

Logs: `logs/orbis-*.txt`. Rollback state: `dump/.CUSA35792-base.orbis-install/` (keep beside the dump).

### Merged EU dump: `dump/CUSA35792-base` (53 files, 7,396,616,846 bytes)

| File | Bytes |
| --- | ---: |
| `eboot.bin` | 23,387,464 |
| `Unicorn.CPK` | 6,254,774,312 |
| `UnicornPatch.CPK` | 1,006,008,888 |
| `Unicorn_DE.CPK` / `Unicorn_ES.CPK` / `Unicorn_FR.CPK` / `Unicorn_IT.CPK` / `Unicorn_US.CPK` | 15,661,776 / 15,674,064 / 15,618,768 / 15,686,352 / 14,312,128 |
| `sce_discmap.plt` / `sce_discmap_patch.plt` | 3,288,792 each |
| `sce_module\` (12 `.prx`: libc, Fios2, NpToolkit2, NpCppWebApi, JobManager, AudioLatencyEstimation, Face, FaceTracker, Hand, HandTracker, HeadTracker, S3DConversion) + `sce_sys\` | — |

There are no `Unicorn_CN/TW/KO.CPK` in the EU dump (the Asia text-language slots do not apply).

* `eboot.bin` SHA-256: `ddb096891afa19a92f58b4ce4acb63cda7e6b7c71390a24ef214bb4cfbe2d02f`
* `sce_sys\param.sfo` SHA-256: `b31d685e927905631a833cc57ea3b8d8fc1f01906f5e63b2f3d1a19c68fe2107`
  (TITLE `Unicorn Overlord`, TITLE_ID `CUSA35792`, APP_VER `01.05`, VERSION `01.00`, CATEGORY `gp`)

## 3. Preparation with the upstream scripts (pure Python, all exit 0)

```
Unicorn Overlord | entry=0x80 | image=37,023,552 bytes
720 imported symbols; 86,401 relocations; 44 required modules
Unavailable non-loadable metadata headers: [10]; not a byte-exact ELF reconstruction
libc _init_env verified RET: True
Linked native libc: base=0x2350000, 161 fallback exports, TLS=1152 bytes; eboot TLS=0 bytes, fs->gs patched=0
Linked modules: libc.prx@0x2350000, libSceFios2.prx@0x2480000, libSceNpToolkit2.prx@0x2610000,
                libSceNpCppWebApi.prx@0x26d0000, libSceJobManager.prx@0x2cd0000;
                414 native bindings, 690 imports left to the host runtime, fs->gs patched=0
AppContent profile: SKU=full (probe setting), user params=[0, 0, 0, 0], mounted add-ons=0
Patches: no patch profile for CUSA35792: none applied
```

`eboot_supported()` (`scripts/patches.py`) returns `None` for `CUSA35792`: the title is not in
`SUPPORTED_EBOOTS` (those hashes are only for the CUSA36381 features; the EU eboot is intentionally not
whitelisted as "supported" for code-hook patches).

## 4. Code change: EU launch profile

* `upstream/scripts/game_profiles.py` — added the `'CUSA35792'` entry after `'CUSA36381'` (Asia entry untouched):
  * `native_modules`: `libSceNpToolkit2.prx`, `libSceNpCppWebApi.prx`, `libSceJobManager.prx` (all three are
    bundled in the EU dump; linking them removes the unresolved C++ `libSceNpCppWebApi` imports — 414 native
    bindings instead of 187, and no unresolved `libSceNpCppWebApi`).
  * `archives`: `Unicorn.CPK`, `UnicornPatch.CPK`, `Unicorn_US.CPK`, `Unicorn_FR.CPK`, `Unicorn_IT.CPK`,
    `Unicorn_DE.CPK`, `Unicorn_ES.CPK`.
  * No `mod_archive_merge`: the Asia Switch-text merge/slots are CUSA36381-specific.
  * No `defaults`/`forced`: the profile supplies launch inputs only.
* `upstream/tests/test_game_profiles.py` — new (2 tests): EU profile assertions and Asia profile unchanged.

Tests (`python -m unittest discover -s tests` from `upstream/`, Python 3.13.17):

```
Ran 222 tests in 27.107s
FAILED (errors=2, skipped=31)
```

The 2 errors are the pre-existing Windows symlink-privilege ones (`OSError: [WinError 1314]`, creating
directory symlinks in `tests/test_mods.py::test_windows_non_ntfs_rejects_non_empty_leftover_and_cycles` and
`tests/test_prepare_cache.py::test_a_view_of_the_same_game_with_other_archives_is_the_same_image`). They were
already present in the untouched baseline (then 220 tests: 2 errors, 31 skipped). `test_game_profiles.py`
alone: `Ran 2 tests ... OK`.

## 5. Readiness probes (prebuilt upstream v1.8.0 Windows release)

Release: `Unicorn-Overlord-PC-windows.zip` (GitHub `hachi23/unicorn_overlord_pc` v1.8.0), unpacked to
`tools/prebuilt/app/Unicorn Overlord PC/`. Zip SHA-256
`65723E9CBFE2F3DE3BED374AC3C94A462C1D8743B19D44DE7EF8E1E4884A0F37` matches the release `SHA256SUMS`.
It contains **two** game executables: `_internal/runtime/bin/vwport.exe` (native renderer, v1.8.0) and
`_internal/runtime/bin/shadps4/vwport.exe` (shadPS4 edition, source branch head `07663d76df9b`, v1.6.3-era).

| Probe | Command (from workspace root) | Result |
| --- | --- | --- |
| Native `--check-imports` | `tools\prebuilt\app\Unicorn Overlord PC\_internal\runtime\bin\vwport.exe upstream\out\boot-linked.bin --content-profile upstream\out\content.bin --app0 dump\CUSA35792-base --user user-eu --check-imports` | `Vulkan: Intel(R) Iris(R) Xe Graphics, Vulkan 1.3.280`; `GPU: window and Vulkan presenter ready; SDK 0x05050001, 160 HLE symbols`; **`Imports: 0 missing`** (`logs/vw-stdout.txt`) |
| shadPS4 `--check-imports` | same with `...\bin\shadps4\vwport.exe` | `GPU: window and Vulkan presenter ready; SDK 0x05050001, 327 HLE symbols`; `VideoOut: vblank 60 Hz, frame limit 0 FPS`; **`Imports: 0 missing`** (`logs/shad4-check-imports.stdout.txt`; stderr: `GPU selected: Intel(R) Iris(R) Xe Graphics; ... Vulkan: 1.3.280; integrated: yes` + non-fatal extension/format warnings and one missing `profile.bin` cache message) |
| Native launch attempt | `...\bin\vwport.exe upstream\out\boot-linked.bin --content-profile upstream\out\content.bin --app0 dump\CUSA35792-base --user user-eu-native --timeout 30` | stdout ends at `GPU: window and Vulkan presenter ready; ... 160 HLE symbols`; stderr: **`ERROR: this build draws only Unicorn Overlord CUSA36381 v01.04 or the Hong Kong 1.05 package`** (`logs/native-launch.*.txt`) |

`--check-imports` initialises the full GPU presenter on this machine (window + Vulkan device), so both
builds' Vulkan requirements are satisfied by Iris Xe (Vulkan 1.3.280, driver 101.5542).

### Vulkan capability on this machine (`logs/vulkaninfo.txt`)

```
deviceName = Intel(R) Iris(R) Xe Graphics ; apiVersion = 1.3.280 ; driverVersion = 101.5542
sparseBinding = true ; sparseResidencyBuffer = true ; sparseResidencyImage2D = true ; sparseResidencyImage3D = true
sparseResidency2Samples/4Samples/8Samples/16Samples = true ; sparseResidencyAliased = true
VK_KHR_buffer_device_address : extension revision 1 ; VK_KHR_push_descriptor : extension revision 2
```

So the shadPS4 edition's sparse-buffer requirement is met. (There is no separate `VK_EXT_sparse_residency`
extension string; the features are core Vulkan 1.1 properties, all true.)

## 6. shadPS4-edition EU launch — verified evidence

Environment (dev tree `upstream/run.py`, packaged shadPS4-edition probe):

```powershell
$env:VW_GAME_DIR   = "C:\Users\Smajo\Documents\Unicorn overlord\dump\CUSA35792-base"
$env:VW_DATA_DIR   = "C:\Users\Smajo\Documents\Unicorn overlord\run-eu"
$env:VW_ALLOW_OTHER_EBOOT = "1"
$env:VW_PROBE      = "C:\Users\Smajo\Documents\Unicorn overlord\tools\prebuilt\app\Unicorn Overlord PC\_internal\runtime\bin\shadps4\vwport.exe"
$env:VW_RENDERER   = "shadps4"
$env:VW_TIMEOUT    = "40"
$env:VW_FRAME_STATS = "1"
cd upstream ; python run.py
```

(`VW_ALLOW_OTHER_EBOOT=1` is not needed for `run.py`'s own check here — `eboot_supported()` returns `None`
for an unknown title — but is set as a safeguard. `VW_TIMEOUT` is the probe's stall watchdog, not a run
limit.) Full console output: `logs/eu-launch-shadps4.stdout.txt` (stderr empty), mirrored to
`run-eu/logs/run-*.log` and `run-eu/last_run.log`.

Log highlights (line numbers in `logs/eu-launch-shadps4.stdout.txt`):

* `Renderer: shadPS4 (...\bin\shadps4\vwport.exe)`; `Game: CUSA35792 v01.05`; `Patches: no patch profile for CUSA35792: none applied`
* `GPU selected: Intel(R) Iris(R) Xe Graphics; driver: Intel Corporation 101.5542; Vulkan: 1.3.280; integrated: yes`
* `GPU: draw preparation workers: 6 (+1 scanner, 12 hardware threads)`; `Overlay: menu ready (Insert or R3+L2)`
* `GPU: window and Vulkan presenter ready; SDK 0x05050001, 327 HLE symbols`; `VideoOut: vblank 60 Hz, frame limit 0 FPS`
* `Mapped 47071832 bytes, 18 segments; applied 90011 relocations` (EU 37.0 MB image + linked modules)
* `Starting linked module 0..4 ... Module N initializer returned 0` (libc, Fios2, NpToolkit2, NpCppWebApi, JobManager)
* `Entering original x86-64 code at guest offset 0x80`; `Runtime: _init_env returned (verified libc implementation: RET)`
* `Runtime: guest thread 'CRI FS File Access 0' created`; `'RenderDLThread'`; `'CRI Audio Output'`; `pad opened for user 1 (SDL gamepad or keyboard)`
* `Runtime: audio backend wasapi`; `audio device 2 ch, 48000 Hz, 480 frames`; `audio port 0 opened (type 0, 8 ch, float, 256 frames, mixed to stereo)`; `Ajm context initialized (ATRAC9 via LibAtrac9, MP3 via FFmpeg)`
* `Runtime: save data 'GLOBALDATA' mounted at /savedata0 (existing)` — and the game wrote
  `run-eu/user/savedata/1/CUSA35792/GLOBALDATA/UCGLOBALDATA.DAT` (+ `param.bin`, `icon0.png`)
* Translated shader cache: `run-eu/user/cache/CUSA35792/*.spv`
* Frame statistics (every ~5 s): `Frame stats: 41.7 FPS`, `36.0`, `38.5`, `40.0`, `43.5`, `43.0`, `59.4` (median 16.67 ms), `49.4`, `32.0`, `33.4`, `34.1`, `28.6`, `26.5`, `52.4`, `35.2`, `33.4`, `37.5`, `35.4`, `37.3`, `32.4`, `40.9` FPS …; draws per frame ramp from `4` to ≈`7,300` (≈140,000 draws/s pipelined at ~31–44 submissions/s); `0` write faults in the late stats; `thread failed`/`ERROR`/`STOP` lines: none.
* The run was **killed by the harness after a 180 s wait** (no clean exit was exercised; `Start-Process`
  exit codes were not retrievable in this environment).

### Frame-dump / screenshot evidence (short 23 s direct run)

```powershell
$env:VW_FRAME_DUMP_TRIGGER = "...\logs\frame_trigger" ; $env:VW_DUMP_DIR = "...\logs\frames"
Start-Process $vwS -ArgumentList 'run-eu\out\boot-linked.bin','--content-profile','run-eu\out\content.bin','--patches','run-eu\out\patches.bin','--app0','dump\CUSA35792-base','--user','run-eu\user','--timeout','0' -PassThru -NoNewWindow -RedirectStandardOutput logs\eu-shot.stdout.txt -RedirectStandardError logs\eu-shot.stderr.txt
# 18 s: screen capture logs\eu-shot-18s.png ; trigger file created ; 23 s: logs\eu-shot-23s.png ; Stop-Process -Force
```

* Process alive at 18 s and at 23 s; force-stopped afterwards; no `vwport.exe` left running.
* `logs/frames/output_000_1632x918.raw` (5,992,704 B) → `logs/output_000_1632x918_conv.png`
* `logs/frames/display_000_1920x1080.raw` (8,294,400 B) → `logs/display_000_1920x1080_conv.png`
* Both images show the game's own photosensitivity warning screen in correct 1080p text
  ("This game contains sequences with flashing screens and other flash effects. …"), i.e. real EU game
  rendering, not a blank/black frame. Desktop captures: `logs/eu-shot-18s.png` (165,411 B),
  `logs/eu-shot-23s.png` (73,099 B).
* Copies for the record: `docs/evidence/eu-warning-1632x918.png`, `docs/evidence/eu-warning-1920x1080-display.png`,
  `docs/evidence/eu-screen-18s.png`, `docs/evidence/eu-screen-23s.png`.

## 7. What works and what does not (EU, today)

Works (shadPS4-edition build, v1.8.0 release zip):
* Loads only the user's own extracted/merged EU dump (`dump/CUSA35792-base`); no game files are shipped.
* Boots the EU executable, initialises PS4 runtime services, audio (WASAPI, 2 ch 48 kHz), pad (SDL3),
  save data, CRI file system, GPU HLE (327 symbols), renders at 1920x1080 (presented in a 1632x918 window).
* The host-side ImGui overlay initialised (`Overlay: menu ready (Insert or R3+L2)`).
* Logs go to `run-eu/logs/run-*.log` and `run-eu/last_run.log`.

Not available for EU (CUSA36381-only code hooks in `src/unicorn_*.h` / `probe.c`, gated by
`unicorn_known_build()`): render resolution patches (720p/900p/1440p/4K supersampling, Pro path), ultrawide/
Vert+ aspect ratios, PC rows in the game's Options screen, Xbox/PS/Nintendo button-icon switch, Exit Game
entries in the game's menus, mouse cursor hook on the battle map, text-language switching, True Zenoiran
unlock, battle preview/timer patches. Patches also report `no patch profile for CUSA35792: none applied`.

Not yet verified: interactive input (keyboard/gamepad presses driving menus), progress past the warning
screen to the title/gameplay (the 180 s run's later stats — 6,000–7,300 draws/frame — suggest heavy scenes
were reached, but no frame was captured then), audio audible output, clean exit, long-run stability/memory,
a controlled performance benchmark, and the launcher's first-run flow for EU.

## 8. Build status on this machine

* **Prebuilt release**: downloaded, SHA-256 verified (above); both `vwport.exe` builds executed as described.
* **MSYS2 CLANG64 source build**: MSYS2 installed additively to `C:\msys64` via winget
  (`winget install --id MSYS2.MSYS2 -e --accept-source-agreements --accept-package-agreements --silent --disable-interactivity`, exit 0).
  The package install (`pacman -Sy --noconfirm --needed git patch make tar xz mingw-w64-clang-x86_64-{toolchain,cmake,ninja,pkgconf,python,nasm,vulkan-headers,vulkan-loader,glslang,sdl3,ffmpeg}`,
  160 packages, 598 MiB download) was still in the download phase at the end of this session
  (`logs/msys2-pacman.log`; 20 `.pkg.tar.zst` cached, 5 `.part` in flight, `C:\msys64\clang64\bin\clang.exe`
  not yet present). **No source build of `vwport.exe` was completed**; the release binaries were used instead.
* The `shadps4-edition` branch source is available (branch head `07663d76df9b`, release asset
  `unicorn-shadps4-source-07663d76df9b.tar.gz`); the packaged `shadps4\vwport.exe` corresponds to it.
  Building it from source was not started.

## 9. Blockers, decisions, next steps

1. **Native fast renderer for EU is a reverse-engineering task.** `src/native_rec.c` hooks 29 functions of
   the game's statically linked Gnmx/engine library at hard-coded **v01.04** image offsets
   (`0x2146d0`–`0x21c1f0`, `0x3ede0`, `0x20df20`), relocated through `unicorn_address()`
   (`src/unicorn_build.h`: `UNICORN_V0104`, `UNICORN_HK0105` only). `probe.c:1183-1184` aborts any other
   build. The documented method (`docs/dev/NATIVE_RENDERER.md` §4, `tools/re/map_addresses.py`) needs the
   **known v01.04 eboot (CUSA36381) as the reference ELF** to anchor-map addresses into the new build.
   The user's EU dump alone does not provide that reference; without it, locating the 29 hooks + data sites
   in the EU v01.05 eboot would require independent RE (Ghidra/disassembly from scratch).
   The same applies to the per-feature hook sites (render scale, Options tables, button icons, Exit Game,
   mouse, ultrawide, etc.).
2. **Launcher/packaging for EU is a product decision.** `launcher/vw_launcher.py` `GAMES['unicorn']` accepts
   only `CUSA36381` (title check + single `title_id`). Running EU today needs the `run.py` environment
   shown in §6 (or a small wrapper). A proper EU entry should default to the `shadps4` renderer binary
   (native refuses EU), note that PC-only features are unavailable, and keep CUSA36381 on the native
   renderer.
3. **ShadPS4-edition route for EU (works now, frozen binary).** Source branch `shadps4-edition`
   (v1.6.3, `07663d76`) has no known-build gate for drawing and only skips the Unicorn hooks for unknown
   builds. Modifying it for EU (e.g. 720p/4K render-size patches, PC rows, launcher) needs the same EU
   code-address mapping as (1) for each patch, but no native-renderer hook map.
4. **Finish the source build** (when the MSYS2 download completes):
   `C:\msys64\usr\bin\bash.exe -lc "cd '/c/Users/Smajo/Documents/Unicorn overlord/upstream' && bash build.sh"`
   (`packaging/deps.sh` refuses paths with spaces, so the static `--static` build needs a space-free path or
   a `subst` drive), then `out/vwport.exe out/boot-linked.bin --check-imports` and the C/GPU tests
   (`ninja -C out/gpu gpu-platform-test`, `bash build.sh --test` where applicable on Windows).
5. **Runtime checks still to do** on the working shadPS4 path: press Cross (`VW_PAD_FILE`/`tools/press.sh`)
   to pass the warning screen, capture title/gameplay frames, listen to audio, test graceful exit, and
   measure FPS at fixed scenes with `VW_FRAME_STATS=1 VW_VSYNC=0`.

## 10. FSR 3.1, input, launcher (gated on a real runtime path)

* **FSR 3.1** was not integrated. AMD's GPUOpen documentation for FSR 3.1 upscaling states it is a temporal
  algorithm requiring per-frame **depth buffer, motion vectors, camera jitter, reactive/T&C masks** (and
  shader model 6.2 / Vulkan GLSL 450 with samplerless texture functions). The port draws a 2D layered
  sprite pipeline with no depth/motion-vector buffers, so FSR 3.1 upscaling has no valid inputs here;
  upstream already ships spatial **FSR 1 + RCAS sharpening** (and Anime4K) in its presenter for the
  supported Asia build. Revisit only alongside the native renderer work.
* **Input**: upstream uses SDL3 gamepads (`SDL_OpenGamepad`) + keyboard/mouse with configurable bindings
  (`VW_KEY_MAP`/`VW_PAD_MAP`, Controls tab), and the EU run log shows `pad opened for user 1 (SDL gamepad or
  keyboard)`. No new binding work was done; DS4/Xbox-specific behaviour and interactive input on the EU
  path were not exercised.
* **Launcher**: the working EU path is the developer `run.py` invocation above. No standalone polished
  launcher was built (and none was mocked); the existing `vw_launcher.py` would reject the EU dump until
  step 9.2 is done.

## 11. Files (this session)

Changed / added in `upstream/` (uncommitted):
* `scripts/game_profiles.py` (+12 lines: `CUSA35792` profile)
* `tests/test_game_profiles.py` (new, 2 tests)
* `docs/EU_CUSA35792.md` (this file)

Workspace-level (not in git):
* `docs/EU_CUSA35792.md`, `docs/evidence/*.png`
* `.agent/PLAN.md`, `.agent/notes.md`, `.agent/EU_CUSA35792.md` (working notes)
* `upstream/out/*` (generated preparation output), `dump/CUSA35792-base/` (+ `dump/.CUSA35792-base.orbis-install/`),
  `run-eu/` (logs, user dir, prepared out), `tools/orbis/`, `tools/prebuilt/`, `logs/`
* `C:\msys64` (MSYS2 install, additive)

## 12. Update (session 2): reference classification and EU baseline stabilization

### 12.1 Reference `saulob/dragons-crown-pro-pc` (HEAD `f0fd881`, Release 2.1.0, GPL-2.0-or-later)

**Classification: NOT static recompilation.** It runs the game's original PS4 x86-64 code directly on the PC CPU,
replaces the PS4 libraries with its own runtime, and draws through a **vendored shadPS4 video core** (PM4 command
processing, runtime GCN to SPIR-V *shader* recompiler, Vulkan). FEXCore x86-64→ARM64 translation exists only in
the Android target. The only "recompiler" in the tree is `gpu/shadps4/shader_recompiler/`; "recomp" manifests are
RecompLauncher packaging files. Source evidence: `scripts/prepare_image.py:22,55-69,97` (`DCPBOOT1` boot image =
copied ELF segments + relocations + linked `.prx`), `src/loader.c:1536-1547` (enters the original code at `entry`),
`src/guest_cpu.h:5-6`, `src/guest_cpu_native.c:2,18-19` (backend "native x86-64"; FEX only in
`android/native/CMakeLists.txt:289-309`), `gpu/CMakeLists.txt:1-2,43-44,54-61` (shadPS4 `video_core` +
`shader_recompiler` + `gnmdriver` + `videoout` + `equeue` compiled into `dcpgpu`), `gpu/VENDOR.txt:1-2`
(shadPS4 commit `b4e7ae7`), `src/dcpgpu.h:1,32,42`, root `CMakeLists.txt:183-208` (final executable = loader +
runtime + hooks + launcher + `dcpgpu`). Its `gpu/VENDOR.txt` names the same shadPS4 commit and backported fixes
as the UO `shadps4-edition` branch: **same video-core family as our EU baseline**.

DCP supports 8 builds over 4 regions with a per-build identity/profile table (`scripts/game_profiles.py`,
C++ mirror `launcher/game_profile.cpp`) and **masked byte-signature site locators** for non-reference builds
(`launcher/build_scan.h`, `build_scan_sites.cpp`, `feature_sites.cpp`: `SiteSpec{pattern with "??", anchor,
expected, reference[5]}`, call/jump `RelationSpec`, unique/missing/ambiguous statuses, refusal unless every site
resolves, `SolidFingerprint`), exercised by contract/parity tests on synthetic executables
(`tests/parity/build_contract.*`, `tests/feature_sites_tests.cpp`). The *mechanism* is generic; the pattern tables
are Dragon's Crown Pro code bytes and must not be used for Unicorn Overlord.

DCP's launcher is TRG Launcher 1.1.0 (MIT, pinned in `gpu/deps.txt:9`) wrapped around `dcp_launcher_core`
(`launcher/CMakeLists.txt:1-50`), with its own FPKG extractor (`launcher/pkg_extract.cpp`, `scripts/pkg_extract.py`)
and a RecompLauncher manifest (`recomplauncher.json`, `.recomp.json`). Upscaling: SMAA 1x → FSR 1 → RCAS
(`docs/GRAPHICS.md:135-141`); the inherited temporal upscaler (FSR 3.1, FSR 4, DLSS, TAA) with God of War III
motion vectors was **removed and never ran** (`docs/GRAPHICS.md:364-368`, `gpu/VENDOR.txt:4-6`) — DCP does not
integrate FSR 3.1 either. Full review: `docs/DCP_REFERENCE_REVIEW.md`.

**Routing consequence (EU CUSA35792 only):** the route that matches the reference is the UO `shadps4-edition`
baseline — the binary that already boots and renders the EU dump. No native-renderer address RE and no
CUSA36381 reference dump are needed; adopt DCP's per-build profile/capability discipline instead.

### 12.2 Stabilization run: scripted Cross input and multi-frame capture (EU, shadPS4-edition prebuilt)

Direct launch of `tools\prebuilt\app\Unicorn Overlord PC\_internal\runtime\bin\shadps4\vwport.exe` with
`run-eu\out\{boot-linked.bin,content.bin,patches.bin}`, `--app0 dump\CUSA35792-base --user run-eu\user --timeout 0`,
plus `VW_FRAME_STATS=1`, `VW_PAD_FILE=logs\pad-eu.txt` (Cross written for 0.6 s, then emptied, four times) and
`VW_FRAME_DUMP_TRIGGER=logs\frame_trigger2` / `VW_DUMP_DIR=logs\frames2` (bounded ~45 s, then force-stopped).

The game's own 1920x1080 display buffer (dumped on trigger, converted with `tools/uo_raw2png.py`) shows the boot
sequence advancing under scripted input:

| Frame dump | Input before it | What the screen shows |
| --- | --- | --- |
| `display_000` | none | photosensitivity warning text ("This game contains sequences with flashing screens …") |
| `display_001` | Cross #1 | still the warning screen |
| `display_002` | Cross #2 | "This is a work of fiction. Any similarity to actual people, organizations, events, or terminology is purely coincidental." |
| `display_003` | Cross #3 | Vanillaware logo splash |
| `display_004` | Cross #4 | **Unicorn Overlord title screen**: logo, New Game / Load Game / Library / System menu, "©ATLUS. ©SEGA." |

(log lines: `Runtime: pad file: buttons 0x4000 …` then `buttons 0x0` for each press; `Frame dump 0..4`.) Copies:
`docs/evidence/eu-boot-00-warning.png` … `eu-boot-04-title.png` (1920x1080 display buffer) and the 1632x918
presented-frame versions `eu-boot-0N-presented.png`. The `CopyFromScreen` captures of this run captured the host
desktop (agent window), not the game window, and are not used as game evidence.

Frame statistics logged during this ~45 s session (every ~5 s): **12.3 FPS** (first window, 1 shader compile,
worst frame 928.7 ms), **35.4, 40.6, 32.2, 41.5, 28.2 FPS**; after reaching the title screen **143–153 draws/frame**;
0 write faults/s in the steady windows; no `ERROR`/`STOP`/`Traceback` lines. `logs/eu-session.stdout.txt` /
`logs/eu-session.stderr.txt` hold the console logs. This confirms scripted input works and the EU game reaches
its title screen under the shadPS4-edition build on Intel Iris Xe.

## 13. Update (session 3): source build, EU build identity/capability gating

### 13.1 Source build on MSYS2 CLANG64 — done

* MSYS2 installed additively to `C:\msys64` (winget) and the CLANG64 packages installed with
  `pacman -Sy --noconfirm --needed git patch make tar xz mingw-w64-clang-x86_64-{toolchain,cmake,ninja,pkgconf,python,nasm,vulkan-headers,vulkan-loader,glslang,sdl3,ffmpeg}`
  (160 packages; `logs/msys2-pacman.log`).
* `bash build.sh` in `upstream/` (MSYS2 CLANG64, non-static development build) succeeded:
  `out/build-log.txt` = `GPU library and loader: LTO OFF` / `Built .../upstream/out/vwport.exe`.
* Source-built `upstream\out\vwport.exe` on the EU image (`logs/built-check-imports.stdout.txt`, stderr empty):
  `Window: Windowed`, `Window: 1632x918 on windows`, `Vulkan: Intel(R) Iris(R) Xe Graphics, Vulkan 1.3.280`,
  `Swapchain: VSync on (Fifo)`, `Overlay: menu ready (Insert or R3+L2)`,
  `GPU: window and Vulkan presenter ready; SDK 0x05050001, 160 HLE symbols`, **`Imports: 0 missing`**.
  The optional `gpu-platform-test` target was not built by the worker and is not claimed.

### 13.2 EU per-build identity and capability gating (DCP's multi-build discipline, UO facts only)

Modelled on Dragon's Crown Pro PC's per-build identity + capability gating, with no DCP code or patterns:

* `upstream/scripts/game_profiles.py`: the `'CUSA35792'` profile now carries `name`, `region: 'Europe'`,
  `identity` (`content_id` `EP0177-CUSA35792_00-UNICORNOVERLORD0`, `app_ver` `01.05`, `sfo_version` `01.00`,
  `eboot_bytes` `23387464`, `eboot_sha256` `ddb0968…d02f`), `renderer: 'shadps4'`, `native_modules`, `archives`.
  New helpers: `PC_ONLY_FEATURES`, `HOOKED_BUILDS = ('CUSA36381',)`, `IDENTITY_FIELDS`, `build_identity()`,
  `capabilities()`, `observed_identity()`, `identity_matches()` (refuses a listed build whose `param.sfo` values
  or `eboot.bin` differ; returns `None` for titles without a listed identity).
* `upstream/scripts/build_info.py` (new): reads only `sce_sys/param.sfo` and `eboot.bin`; prints build identity,
  region, renderer, and which PC options are available. Exit 0 = matches / not gated, 1 = mismatch or unreadable,
  2 = bad arguments. On the real EU dump (`python scripts/build_info.py "..\dump\CUSA35792-base"`):

  ```
  Game folder: ..\dump\CUSA35792-base
  Title: CUSA35792 (content ID EP0177-CUSA35792_00-UNICORNOVERLORD0)
  CUSA35792 01.05: matches the listed build (eboot.bin SHA-256 ddb096891afa19a92f58b4ce4acb63cda7e6b7c71390a24ef214bb4cfbe2d02f)
  Region: Europe
  Renderer: shadps4 (code hooks: none)
  PC options available: none
  PC options unavailable: render_resolution, aspect_ratio, options_rows, button_icons, exit_game_menu, mouse_cursor, text_language, gameplay_patches
  BUILD_INFO_EXIT=0
  ```

* `upstream/tests/test_game_profiles.py`: 2 existing + 5 new tests (EU profile identity constants; synthetic
  param.sfo + eboot fixture accepted with matching identity; refused with another `APP_VER` or another eboot
  SHA-256; capability gating EU vs Asia; report/exit code). No game files are read by the tests.
  `python -m unittest discover -s tests -p "test_game_profiles.py"` → `Ran 7 tests ... OK`.
  Full suite: `Ran 227 tests in 19.971s / FAILED (errors=2, skipped=31)` — the 2 errors are the known Windows
  symlink-privilege `WinError 1314` errors (`test_prepare_cache`, `test_mods`).
* `git status --short` in `upstream/`: `M scripts/game_profiles.py`, `?? scripts/build_info.py`,
  `?? tests/test_game_profiles.py`, `?? docs/EU_CUSA35792.md` (nothing committed).

## 14. Update (session 3): scripted play beyond the title (New Game opening scene)

Run: direct launch of the packaged shadPS4-edition `vwport.exe` (same arguments as §12.2) with
`VW_PAD_FILE=logs\pad-eu3.txt` (Cross written for 0.5 s, then cleared, repeated every ~1.9 s for ~30 presses),
`VW_FRAME_DUMP_TRIGGER=logs\frame_trigger3`, `VW_DUMP_DIR=logs\frames3`, `VW_FRAME_STATS=1`; bounded ~2 min, then
force-stopped; no `vwport` left. Logs: `logs/eu-play.stdout.txt` (2,547 lines), `logs/eu-play.stderr.txt`
(21 lines: Vulkan/driver warnings only). No `ERROR`/`STOP`/`Traceback`/fatal lines.

The game's own 1920x1080 display buffer (12 dumps `logs\frames3\display_000..011_1920x1080.png`, converted with
`tools/uo_raw2png.py`; presented 1632x918 versions `output_000..011_1632x918.png`):

| Dump | Screen |
| --- | --- |
| 000–002 | photosensitivity warning text |
| 003 | "This is a work of fiction…" disclaimer |
| 004 | Vanillaware logo splash |
| 005 | **"Now Loading…"** screen with hourglass — the title's New Game was confirmed and loading began |
| 006, 007 | fade frames (white, then dark) into the opening scene |
| 008 | prologue story scene: palace garden in rain, two knights, bright central light |
| 009, 010 | story scene with dialogue box: **Ilenia — "Though you still can. A sole rider, with Alain at your side."** |
| 011 | **Ilenia — "And pray, safeguard the Ring"** (dialogue text mid reveal) |

So the EU CUSA35792 dump advanced on the shadPS4-edition build: warning → fiction → Vanillaware logo → title
screen (passed; the title frame itself was captured in §12.2) → "Now Loading…" → **New Game opening story scene
with dialogue boxes and text rendering**. The scene frames (006–011) show a very bright white bloom in the centre
of the garden; it is recorded as observed, not judged a defect or a feature without a reference image.

Frame statistics, 20 windows (FPS, draws/frame, idle%): `3.7 / 2 / 267%` (boot), `19.6 / 8`, `36.4 / 9`,
`37.9 / 9`, `25.7 / 13` (menus/logo), `52.8 / 148` (title), then `28.4 / 215`, `29.8 / 453`, `24.3 / 4,078`,
`24.6 / 5,659`, `21.0 / 7,792`, `38.7 / 1,932`, `33.0 / 3,226`, `26.6 / 4,068`, `30.2 / 4,107`, `26.5 / 4,202`,
`28.7 / 4,135`, `31.2 / 3,951`, `29.6 / 4,167`, `28.2 / 4,527`. Frame-pacing medians alternate **16.7 ms** and
**33.3 ms** (60 Hz VSync FIFO quantization); steady story scene ≈ 26–31 FPS at ~4,000–4,200 draws/frame.

## 15. Update (session 4): white-dome glitch in the prologue story scene — diagnosed and fixed

### 15.1 Symptom and attribution (evidence)

The EU CUSA35792 prologue story scene on the shadPS4-edition renderer showed a large white dome over the
courtyard instead of the dark, blue-green rainy garden (compare `docs/evidence/white-dome-fix/before-built-display_003.png`
and `before-built-display_004.png` with the fixed frames `after-fix-display_007-fountain.png` and
`after-fix-display_008-dialogue.png`).

Frame-analyzer capture (`logs/capture1/frame_20261220-025321_1.txt`, 16 passes) + SPIR-V disassembly
(`logs/spirv/`): the frame's post chain ends in a 1920x1080 composite (`fs 66480ee3`,
`out = 1 - (1-t)(1-u)(1-s*A0)`) sampling the scene `s` (`0x10c7b30000`), a 320x180 additive glow target
`t` (`0x10c7a58000`), and a 192x108 glow target `u` (`0x10c7948000`). Diagnostic SPIR-V patches for the
composite (loaded from `user/shader/patch/`, validated with `spirv-val`) attributed the artifact:
- `bypass` (composite stores `s`) and `no_t` (composite drops the `t` factor): clean courtyard frame.
- `no_u`: dome still present. `show_t`: `t` itself is near-white in the dome and near-black outside.
So the dome is in the 320x180 target `t`, written by pass #12 (`fs 9918f09c`, blend SrcAlpha/One,
10 radial taps toward an animated light centre, alpha `k*max(0,1-dist)`). The blend-state
`has_alpha_masked_out` workaround was ruled out by tracing the real pipeline key and draw registers
(`shader_mask=0xf`, `has_alpha_masked_out=0`, `src=4 dst=1`). The patch-loader path used by the tests
was also corrected (patch dir is `<cwd>/user/shader/patch/`, not `--user`).

Toggle bisection with `VW_DISABLED_OPTIMIZATIONS`:
- `VW_DRAW_PIPE=0` and `VW_VK_RECORD_THREAD=0`: dome unchanged (not the draw pipe or recorder thread).
- `VW_DISABLED_OPTIMIZATIONS=0x3FFFFFFF400FFFFF` (all): clean frames.
- `VW_DISABLED_OPTIMIZATIONS=0x20000000000000` (only bit 53, `VwToggle::FillShaderClear`): clean frames.
- Forcing `loadOp=clear` on the target bind (`VW_FORCE_TARGET_CLEAR=0x10c7a58000`) also produced clean frames:
  the real compute-fill + buffer-upload path (FillShaderClear disabled) keeps guest memory/buffer and the image
  in sync, while the `FillShaderClear` HLE fast path (`ExecuteFillShaderHLE` -> `Runtime::ClearImage` ->
  `vkCmdClearColorImage`) left the additive target effectively uncleared before the glow pass, so the glow
  accumulated to white. Recorded command order and tracked layout transitions were otherwise well formed;
  the exact driver-level reason the HLE clear did not take effect was timeboxed and is recorded as follow-up.

### 15.2 The fix (smallest maintainable fallback)

`reference/uo-shadps4-edition` is at HEAD `07663d76df9b2c07caef1fed065e6f0a78731d3d` (clean, no commits).
The only source change (1 file, +11/-1) is `gpu/shadps4/video_core/renderer_vulkan/vk_shader_hle.cpp`:
`ExecuteFillShaderHLE` now returns early by default (only `VW_FILL_SHADER_CLEAR=1` re-enables the HLE,
for diagnostics/performance experiments). All temporary diagnostic instrumentation (clear/tint/force-clear/
constant-shader/barrier traces, ShaderPatch logging, `VW_PATCH_SHADERS` plumbing) was removed by restoring
the branch to HEAD before applying the fallback. No unrelated renderer optimization is disabled. The
original compute-fill shader + buffer upload path runs instead, which is the correct behaviour.

Build (clean, verified timestamp): `bash build.sh` in `reference/uo-shadps4-edition` -> `BUILD_EXIT=0`;
`reference/uo-shadps4-edition/out/vwport.exe` written `2026-12-20 05:31:40`, 124,222,464 bytes, SHA-256
`C37B216013AE5747DDB98C21ADDA5007D404CA25F77308E50CB6F969CD6743A8`; `--check-imports` on
`dump/CUSA35792-base` -> `Imports: 0 missing`, `327 HLE symbols` (`logs/fix-check-imports.txt`).

### 15.3 Verification (fixed binary, default env, no patches/debug env)

Deterministic scripted run (`VW_PAD_FILE` Cross inputs, `VW_FRAME_DUMP_TRIGGER`, `VW_PIPELINE_CACHE=0`):
9 full frames dumped across warning/logo/transition/title/story into `logs/fix/frames/display_000..008_1920x1080.png`.
- stdout 1,004 lines, 0 error-signature matches; stderr 21 lines (Intel Vulkan capability warnings only);
  no leftover vwport.
- Intro frames `000`–`005` are the expected dark transition screens; `006`–`008` are rendered content.
- Story frames: `display_007` (fountain courtyard, top mean (78,62,48), bottom (56,48,37)) and `display_008`
  (garden Josef/Ilenia dialogue, top (69,69,59), bottom (75,65,53)) — dark/blue-green rainy garden, both
  characters correctly shaded, no white dome. Pre-fix dome reference: top (238,243,246); earlier clean
  force-clear reference: top (69,68,59). Report: `logs/fix-verify-report.txt`.

### 15.4 Performance cost of the fallback (same workload, `VW_FRAME_STATS=1`)

`logs/fix-perf-summary.txt` (scripted story timeline; windows with `draws >= 100`, n=6):
- default fix (FillShaderClear HLE off): mean FPS **28.48**, mean median **33.34 ms**
- `VW_FILL_SHADER_CLEAR=1` (HLE on, glitchy): mean FPS **33.17**, mean median **30.20 ms**
So the safe default costs roughly **-14% FPS / +3.1 ms median frame time** on this Intel Iris Xe machine
(VSync-quantized). Raw: `logs/fix/perf/perf_fix.stdout.txt`, `logs/fix/perf/perf_hle.stdout.txt`.

### 15.5 Follow-up

- Root mechanism inside the `FillShaderClear` HLE fast path (`clearColorImage` clear not honoured before the
  additive glow pass) is not fully proven; the barrier-closure trace (`Barrier_t`) was not completed before the
  timebox. A future fix can repair or narrow the HLE (e.g. accept only patterns where the clear is provably
  effective) and restore the ~14% gain; until then keep `VW_FILL_SHADER_CLEAR` default off.
- Evidence: `docs/evidence/white-dome-fix/` (before/after frames, `fix-verify-report.txt`, `fix-perf-summary.txt`,
  `fix-diff.txt`, `fix-build.txt`, toggle/bisect reports, launcher smoke report).

## 16. Update (session 4): gameplay/input/save/performance + EU launcher resumed

- **Gameplay / input / save:** the scripted Cross-input runs drive the full warning -> fiction -> Vanillaware logo ->
  title -> New Game -> prologue story sequence through `VW_PAD_FILE` (fixed binary, 9 dumps above); the game's own
  save data directory is used through `--user run-eu/user` (existing save data preserved from earlier runs; no
  reset). No input/save regressions observed.
- **Performance:** see §15.4 for the FillShaderClear cost; no other renderer/title setting was changed (title A/B
  from session 3 kept defaults: baseline 50.48 vs vsync=0 50.38 vs frames-ahead=2 45.68 FPS).
- **Launcher (`.agent/staging/launcher/uo_launcher.py` -> `launcher/uo_launcher.py` + `launcher/web/{index.html,style.css,app.js}`):**
  local 127.0.0.1 web UI/backend for the EU build, stdlib-only. Validates the chosen folder against the listed
  CUSA35792 build via `upstream/scripts/game_profiles.py`, reads/writes the shadPS4-edition `vw.ini` keys, launches
  through `upstream/run.py` with `VW_RENDERER=shadps4` and the packaged shadPS4 probe, streams the newest run log,
  and can stop the game.
  Smoke test (`logs/launcher-smoke.txt`, `logs/launcher-test-state/`): static assets 200; `/api/status` ->
  `title_id=CUSA35792`, `identity.ok=true`, 13 settings/schema entries; `/api/validate` ok with eboot SHA-256
  `ddb09689...2d02f`; settings save (`vsync=0`) and reset (`vsync=1`) ok with `vw.ini` written; `/api/launch`
  started pid 21544, after 14 s `running=true` with 160 live log lines, `/api/stop` stopped it (forced-kill exit
  code 1 expected); no server errors, no leftover processes.
  Run it with `python launcher/uo_launcher.py` (options `--no-open`, `--port`, `--game`, `--probe`, `--state-dir`).
- **Tests / artifact hygiene:** see final test log `logs/final-tests.txt` (upstream Python suite unchanged:
  227 tests, 2 known Windows symlink privilege `WinError 1314` errors, 31 skipped); `build_info.py` on
  `dump/CUSA35792-base` still matches (`logs/final-build-info.txt`). Original PKGs untouched, nothing committed or
  published, license notices kept.


## 17. Update (session 5): launcher UI QA, battle/save coverage, performance A/B, release coherence

### 17.1 Launcher visual/product QA (real browser)

The launcher web UI was redesigned to a heraldic dark/gold, Vanillaware-inspired presentation
(`launcher/web/index.html`, `style.css`, `app.js`): system serif display face (Palatino Linotype/Book Antiqua,
Georgia), parchment ink on navy panels, aged-gold rules/rules ornaments, crimson shield with an original inline
SVG crest, a skip link, native form controls with visible focus rings, and a responsive 12-column grid. It is
fully self-contained (no CDN, no web fonts, no images: only CSS ornaments and the inline SVG; the favicon is a
data URI), so the browser makes no requests outside `127.0.0.1`.

Product QA was driven through **Microsoft Edge headless over CDP** by the new script
`launcher/tests/ui_smoke.mjs` (Node 22+ built-ins only, real mouse clicks with hit-test checks, real keyboard
Tab/Arrow keys, screenshots). Report: `logs/ui-qa.txt` (all checks passed); screenshots `logs/ui-qa/*.png`
(copied to `docs/evidence/launcher-ui/`). Highlights:

- **1440×900**: verified EU identity + SHA-256 metadata, probe pill *shadPS4 · white-dome fix*, 4 setting
  groups / 13 persisted controls, 7 "not in Europe build" items, 12 keyboard + 6 gamepad rows, Launch enabled /
  Stop disabled while idle, no horizontal overflow.
- **Self-contained + a11y**: all resources from the launcher origin; 24 interactive elements, every one has an
  accessible name; lang=en, one h1, skip link present; no external images.
- **Keyboard**: Tab order `skip-link → game-dir → Validate folder → Use this folder → Launch game → Reset to
  defaults → Save settings → display_mode → window_size`; 9/9 stops show a ≥2 px outline ring; disabled Stop is
  skipped.
- **Responsive**: 1024×768 (cards 543/382/945/463/463/945 px) and 390×844 (cards 343 px, settings collapse to one
  column) have zero horizontal overflow (`document.scrollWidth - innerWidth = -15` at both; worst right edge
  977/359 px); screenshots captured at all three sizes.
- **Folder validation**: typing a different path disables Launch; a missing folder shows the error line, badge
  *Not validated*, Launch stays disabled; what is typed is not clobbered by polling. *Use this folder* with an
  invalid folder persists it in `state.json` and keeps Launch disabled. The valid `dump\CUSA35792-base` shows
  *Verified build*, Title ID CUSA35792, region Europe, app version 01.05, content ID
  `EP0177-CUSA35792_00-UNICORNOVERLORD0`, SFO 01.00, eboot SHA-256 `ddb09689…2d02f`, and *Use this folder*
  persists it and enables Launch.
- **Settings**: VSync toggle marks unsaved changes; polling does not overwrite unsaved edits; FPS limit select
  and keyboard arrows on the RCAS slider (75→70, number field and readout sync) are collected; *Save settings*
  writes `vsync=0`, `fps_limit=30`, `rcas_strength=70` to `vw.ini` (confirmed via API + file text); *Reset to
  defaults* restores `vsync=1`, `fps_limit=0`, `rcas_strength=75` in file and UI.
- **Launch/Stop via UI**: clicking *Launch game* started a real run (PID 1084); UI showed
  *Running · PID 1084 · 14.9 s*, Launch disabled, Stop enabled, 160 live log lines (10,216 chars) streaming. The
  full launch log (40,468 chars) confirms `reference\uo-shadps4-edition\out\vwport.exe` was the renderer,
  `327 HLE symbols`, and `vw.ini` was loaded. Clicking *Stop game* stopped the tree (`Stopped · exit 1` forced
  kill), re-enabled Launch and disabled Stop. Leftover `vwport`: 0.
- **Errors**: 0 uncaught page exceptions, 0 console errors, 0 requests outside the local origin.

Setting coverage was checked against the runtime rather than assumed: all 13 keys are read in
`gpu/shim/vw_settings.cpp`; FSR 1, RCAS and Anime4K are implemented in the shadPS4 presenter
(`vk_presenter.cpp`, `fsr_pass.cpp`). FSR 3.1 stays absent with the honest explanation already in the UI. FSR 1
only runs when the window is larger than the 1920×1080 game image (not exercisable on this 1080p host; default
off); RCAS/CAS was exercised (the `rcas=0` A/B below shows its measurable cost); Anime4K is off by default.
Input remapping is not duplicated in the launcher (the runtime's `key_map`/`pad_map` format in
`src/runtime_pad.c` is covered by the port's `pad-map-test`); the UI shows the read-only default tables, and the
README documents the in-game overlay (**Insert**, or **R3+L2**) which edits those mappings and settings.

### 17.2 Runtime coverage: prologue → tutorial battle → unit selection → battle menu → save flow

All runs use the fixed `reference\uo-shadps4-edition\out\vwport.exe` with default env (`VW_FILL_SHADER_CLEAR`
unset), fresh user profiles, scripted pad input via `VW_PAD_FILE`, `VW_FRAME_STATS=1`, and periodic 1080p
dumps.

- **Play5 — long scripted play (Cross every ~1.45 s, 200 presses, 27 frames in 3 contact sheets)**:
  `logs\play5\frames` (`sheets\sheet_00..02.png`). Sequence: ATLUS logo (001) → rainy garden story with
  Josef/Ilenia/Alain (004–011; clean, no white dome) → black transition (012) → burning-town flashback cutscene
  with Ilenia/Valmore and the tutorial banner (013–014) → **tutorial battle map HUD** with objective prompt
  *“Select Ilenia's unit with (L), then select Valmore's unit to move to them.”* (015–026). The map appears in
  two palette states — burning orange (015–024) then rainy blue-green (025–026) — with identical layout and
  prompt; both are clean (no white dome, no saturation blow-out). The emulator stayed alive for the whole run
  (`alive=True`) and was stopped cleanly.
  - Log health: 6,917 stdout lines, 75 frame-stat windows, **0** error/assertion/traceback lines in stdout and
    stderr (stderr is only the 21 known Intel Vulkan capability warnings). 399 pad-file state lines
    (`buttons 0x4000` = Cross).
  - Audio/input/save init: `pad opened for user 1`; `audio backend wasapi`; `audio device 2 ch, 48000 Hz, 480
    frames`; `audio port 0 opened (type 0, 8 ch, float, 256 frames, mixed to stereo)`; `save data 'GLOBALDATA'
    mounted at /savedata0 (created)` then `(existing)`; files under
    `logs\play5\user\savedata\1\CUSA35792\`: `GLOBALDATA\UCGLOBALDATA.DAT` (1,671,256 B), `GLOBALDATA.sce_sys\icon0.png`
    (22,528 B), `GLOBALDATA.sce_sys\param.bin` (1,328 B).
  - The shell wrapper logged 11 `Stream was not readable` errors from PowerShell `Set-Content` racing the
    emulator's pad-file reader; the 399 accepted pad-file lines and successful progression confirm inputs were
    delivered. Later scripts switched to `[System.IO.File]::WriteAllText` and had no such errors.
- **Play6 — cutscene controls probe (faster 1.15 s press cadence, 11 frames)**: at 109 total presses the game
  was still in the burning-town cutscene. Pressing **Options** opened the cutscene-controls bar and the
  **“Skip this cutscene? Yes / No”** confirmation (`logs\play6\frames\display_009_1920x1080.png`), showing the
  cutscene menu/skip UI works. It also shows that shorter press gaps let typewriter text swallow presses, so
  the established 1.45 s cadence is kept.
- **Play7 — battle interaction probe (14 frames)**: battle HUD reached at i=108 (frame 002,
  `logs\play7\frames\display_002_1920x1080.png`). Holding the left stick down (`ly=255`, 200 ms) moved the map
  cursor (frames 007); a stick nudge + Cross brought up the **“Valmore's Unit”** stats panel with HP/value
  overlay (frame 009, `display_009_1920x1080.png`), confirming live battle-map cursor/unit selection. Pressing
  **Options** opened the **full in-battle menu** (frame 012, `display_012_1920x1080.png`): Unit Overview,
  Character List, Stage Conversations, Library, System, Return to Overworld, Restart Stage, **Save**, with the
  Victory Conditions panel and Gold/Honors/Renown footer. Square did not close the menu (frame 013). 5,012
  stdout lines, stderr 21, alive throughout, clean stop.
- **Play8 — Save flow (11 frames)**: using the play7 route, Options → 7× D-pad down highlighted **Save**
  (`display_006_1920x1080.png`) → Cross opened **“Save to which file?”** with five *No Data* slots
  (`display_007_1920x1080.png`) → Cross opened **“Do you want to save? Yes / No”** over the stained-glass
  background (`display_009_1920x1080.png`). Cross alone did not advance that dialog in this run.
- **Play9 — tutorial step + save write (5 frames, reusing the play8 profile)**: battle-arrival was still on the
  tutorial banner; the early Options/down/Cross inputs advanced it to the HUD prompt. D-pad left + Cross then
  completed the tutorial's first gameplay step: **Ilenia's Unit** was selected with the **Move** command tooltip
  (*“Move to a specified location”*; unit panel with five character HP/level cards and the *Ilenia's Unit*
  banner) — `logs\play9\frames\display_002_1920x1080.png`. A later Circle → Options → 7× down → Cross opened
  **“Save to which file?”** showing an **Autosave** row and six **No Data** manual slots
  (`display_004_1920x1080.png`). The profile's `UCGLOBALDATA.DAT` SHA-256 hash changed during the run
  (`6FB01CDB31184E71…` → `CC9FE0E73AD71371…`, mtime `06:33:59.804`, size unchanged at 1,671,256 B), so the game
  wrote save data to `/savedata0` (autosave/checkpoint write; the manual slots still showed *No Data*, so a
  manual slot confirmation is not claimed). 4,409 stdout lines, stderr 21, 0 errorish lines; clean stop,
  `vwport=0`.
- **Save/reload scope**: the in-battle Save menu and slot list were reached through real input, and the game
  wrote `GLOBALDATA` save data during play9 (hash/mtime change); a manual slot confirmation and a full quit →
  title **Load Game** reload were not exercised in this timebox and remain documented caveats. Physical
  Xbox/DualShock 4 hardware and audible audio were not verified (no hardware); scripted pad and keyboard input
  are covered.

### 17.3 Performance: safe fixed runtime baseline + settings A/B (Intel Iris Xe)

All measurements on the fixed build (FillShaderClear HLE off) with `VW_FRAME_STATS=1`, VSync on, 1632×918
windowed default unless noted. No default was changed.

- **Battle-scene baseline (play5 tutorial battle map, ~3,637 draws/frame)**: last 28 frame-stat windows:
  **17.70 FPS mean / 50.13 ms median** (draws 3,573–3,679; includes the periodic frame-dump hitches of that
  capture). Story frames in the same run were ~2,700–3,600 draws/frame. This confirms the battle map is the
  heaviest observed scene (~3.6k draws/frame vs 9–12 on title/transitions and ~93–7,700 in story cutscenes).
- **Title→story settings A/B (`logs\perf5-run.txt` holds the full first-batch summary; readback_off retry in
  `logs\perf5\summary.txt`/`logs\perf5-retry-run.txt`)**: identical scripted route, no mid-run dumps, 11
  frame-stat windows per variant; means exclude the final window containing the end-of-route frame-dump hitch.
  - Story band (draws ≥ 100, n=6): **baseline 26.08 FPS / 35.98 ms** (mean draws 3,356).
    `vsync=0`: 24.98 FPS (−4.2%) / 35.66 ms → no gain; VSync stays on.
    `frames_queued=0` (+`VW_FRAMES_AHEAD=0`): 23.92 FPS (−8.3%) / 33.46 ms → worse throughput (its
    `gpu_ticks` printed 0.0% in every window — a stats quirk of that mode); default `1` stays.
    `deferred_readback=0` + `stale_readback=0`: 26.13 FPS / 35.66 ms (≈ no change; first start hit a transient
    Windows error 1450 “cannot create 6080 MiB of guest memory … too little free memory and page file”, the
    standalone retry started cleanly); both defaults stay on.
    **`rcas=0`: 27.57 FPS (+5.7%) / 33.40 ms**; steady across all 10 windows: baseline 27.33 FPS / 34.74 ms vs
    `rcas=0` 29.33 FPS / 30.05 ms (+7.3% FPS). On a 1632×918 window the 1920×1080 image is downscaled and RCAS
    runs as CAS sharpening in the post-process pass, so turning it off saves GPU time at the cost of a softer
    image. It stays **on** by default (quality) and the launcher exposes the toggle for users who prefer
    headroom.
  - End-of-route story frame per variant (same scripted point): baseline top mean (55,47,38) / bottom (72,62,52);
    vsync0 (85,72,52)/(84,79,65); queued0 (84,70,52)/(77,72,58); rcas_off (68,63,48)/(86,78,63). All are
    normal dark story frames with no white dome (max channel 176–238; frame MAE 29–32/255 vs baseline because
    the cutscene animation moment differs slightly between runs — a visual sanity check, not pixel-identity).
    `readback_off` retry frame: `logs\perf5\readback_off-frames\display_000_1920x1080.png`.
  - Hygiene note: the single-variant retry script recreated `logs\perf5` and removed the first four variants'
    raw stdout/frames, so their complete parser summary is preserved verbatim in `logs\perf5-run.txt`; the
    readback_off retry raw files + summary remain in `logs\perf5\`.
- **FillShaderClear barrier timebox revisit**: reviewed `ExecuteFillShaderHLE` (vk_shader_hle.cpp) and
  `Runtime::ClearImage` (`vk_runtime.cpp`: `Transit(eTransferDstOptimal, eClear, eTransferWrite)`, optional
  `FlushBarriers()`, then `scheduler.Record(vkCmdClearColorImage)`), together with the earlier command-order
  trace (`ClearImage_t → Begin_t(loadOp=eLoad) → GlowDraw → CompositeDraw`) and canonical layout-transition
  trace. No small, provably correct barrier/order fix was found within the timebox; the accepted clear not
  being honoured before the additive glow pass remains unexplained at driver level. The default-off fallback is
  kept; the measured cost remains ~**−14% FPS / +3.1 ms** in the earlier fixed same-timeline comparison
  (28.48 FPS / 33.34 ms safe vs 33.17 FPS / 30.20 ms with the faulty HLE on; `logs\fix-perf-summary.txt`). No
  unrelated renderer optimization was disabled.

### 17.4 Release coherence, docs, tests, hygiene

- **Launcher → fixed binary**: `launcher/uo_launcher.py` probes `reference/uo-shadps4-edition/out/vwport.exe`
  first and labels it *shadPS4 edition (built from reference/uo-shadps4-edition, white-dome fix)*; when launching
  that built binary it prepends `C:\msys64\clang64\bin` to `PATH` automatically. The UI QA log confirms the
  fixed exe, 327 HLE symbols and `vw.ini` load on a real launch; the packaged prebuilt release is only a
  fallback and is documented as lacking the fix.
- **Quick start**: root `README.md` added — exact launcher and direct-CLI commands, requirements, folder/config/
  log/save locations, the 13 settings, default controls, unavailable EU features and FSR 3.1 explanation,
  environment switches, test/evidence table, portability note (MSYS2 CLANG64 runtime DLLs + workspace layout;
  no standalone portable package yet) and remaining caveats.
- **Evidence folders**: `docs/evidence/launcher-ui/` (13 UI screenshots, `ui-qa.txt`,
  `launcher-smoke-fixed.txt`, `ui_smoke.mjs`), `docs/evidence/session5-gameplay/` (play5–play9 contact sheets,
  key frames, prompt crops, battle perf summary), `docs/evidence/session5-perf/` (perf5 summaries, run logs,
  readback-off frame).
- **Final checks** (re-run at the end of this session): upstream Python suite 227 tests — 2 known Windows
  symlink-privilege `WinError 1314` errors, 31 skipped (`logs/final5-tests.txt`); `build_info.py` on
  `dump/CUSA35792-base` exit 0 and matches the listed build (`logs/final5-build-info.txt`); launcher
  `py_compile` + `node --check` clean; `reference/uo-shadps4-edition` status shows only
  `M gpu/shadps4/video_core/renderer_vulkan/vk_shader_hle.cpp` (+11/−1) and no commits; original PKG SHA-256
  hashes unchanged; no leftover `vwport` processes. Remaining caveats: physical gamepad/audio unverified, full
  save→reload not exercised end-to-end, FSR 1 not activatable on a 1080p host, FillShaderClear root cause open,
  no portable packaged build.


## 18. Update (session 6): Release + thin-LTO build, steady-scene A/B, manual save → reload, portable package

### 18.1 Build audit and optimized Release build

- Previous active build (`out\gpu\CMakeCache.txt`): `CMAKE_BUILD_TYPE=RelWithDebInfo`, flags
  `-O2 -g -DNDEBUG`, `VW_LTO=OFF`; `build.sh` Windows branch hardcodes RelWithDebInfo and
  `VW_LTO="${VW_LTO:-OFF}"`. So it was optimized but non-LTO with debug info (124,222,464 B,
  SHA-256 `C37B2160…6743A8`), not a Debug/unoptimized build.
- Archived known-good rollback: `out\vwport-known-good-rwdi-nolto.exe`
  (SHA-256 `C37B216013AE5747DDB98C21ADDA5007D404CA25F77308E50CB6F969CD6743A8`, 124,222,464 B).
- Configured a separate tree `out\gpu-release` with MSYS2 CLANG64 (Clang 23.1.8, CMake 4.5.2,
  Ninja 1.13.2, LLD 23.1.8):
  `cmake -S gpu -B out/gpu-release -G Ninja -DCMAKE_BUILD_TYPE=Release -DVW_PGO=off -DVW_LTO=ON
  -DCMAKE_C_COMPILER=clang -DCMAKE_CXX_COMPILER=clang++ -DVW_DEPS=` (`logs\opt-configure.txt`).
  Cache: `CMAKE_BUILD_TYPE=Release`, `CMAKE_CXX_FLAGS_RELEASE=-O3 -DNDEBUG`,
  `CMAKE_C_FLAGS_RELEASE=-O3 -DNDEBUG`, `VW_LTO=ON`, `VW_PGO=off`. CMake's `CheckIPOSupported`
  enabled IPO, which Clang implements here as **`-flto=thin`** on compile and link (255 `flto`
  occurrences in `build.ninja`; vwport link flags `-O3 -DNDEBUG -flto=thin`). Project flags kept:
  `-fno-omit-frame-pointer`, MinGW C++ `-include` shims, `-Wno-deprecated-declarations`,
  `-Wno-missing-field-initializers`; no `-ffast-math`, no `-march`. `atrac9` stays
  `INTERPROCEDURAL_OPTIMIZATION OFF`; miniz is not LTO'd (CMake CMP0069 warning) — safe, documented.
- `ninja -C out\gpu-release vwport`: 270 targets, exit 0 (`logs\opt-build.txt`); new exe **8,210,944 B**,
  SHA-256 `AB8B5B510BFF013E2A4FA86A65549426BF125D994BD336133E379FB9918314F7` (15× smaller: no debug info +
  thin LTO). Copied to `out\vwport-optimized-release-thinlto.exe` and promoted to `out\vwport.exe`.
  No tracked source change this session: branch status still only `M vk_shader_hle.cpp` (+11/−1),
  HEAD `07663d7`, no commits.
- `--check-imports` on the optimized exe: exit 0, `Imports: 0 missing`, `327 HLE symbols`,
  `SDK 0x05050001`; stderr 21 benign Intel capability warnings (`logs\opt-check-imports.txt`/`.err.txt`).
  Launcher probe order finds `out\vwport.exe` first; package test below confirms launch.
- Visual regression (white-dome): matched scripted story captures on both binaries
  (`logs\visual6\known` / `optimized`, 10 frames each, 2 sheets, 0 errors, 2,650/2,647 stdout lines,
  21 benign stderr lines). Both show the clean rainy courtyard/garden dialogue with no white dome; frame
  stats match closely (e.g. frame 007 top `(72,72,61)` optimized vs `(72,71,61)` known, bottom
  `(81,73,59)` vs `(80,73,58)`). Steady confirmation frames also match (title/battle MAE 5.94/5.78 per
  255 at 480×270; story 20.24 due to dialogue-animation timing).

### 18.2 Meaningful performance: steady title / story / battle A/B (known-good vs optimized)

Method (`perf6_run.ps1`, `perf6_parse.py`, summary `logs\perf6\summary.txt`): identical scripted input
timeline, default settings (windowed 1632×918, VSync on, FPS limit off, RCAS on, readbacks on,
`VW_PIPELINE_CACHE=0`), no periodic PNG dumps. One confirmation frame dump happens immediately at scene
arrival (inside the excluded warmup window), followed by 30 s idle with no input/dumps. Main numbers =
trailing 4 complete 5 s `Frame stats` windows (20 s steady), excluding startup and warmup. 1% low is
estimated from mean p99 frame time (1000/p99); worst = max window worst frame; pacing (median, stddev,
p99, >1.5× spike count) is kept per window. Confirmation frames: title menu (New Game highlighted),
rainy courtyard dialogue, tutorial battle HUD prompt.

| Scene (steady 20 s) | Known-good `-O2` no LTO | Optimized `-O3` thin LTO | Δ FPS | Median | p99 | 1% low ≈ | Max worst | Draws/frame |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Title menu | 28.90 FPS | 28.70 FPS | −0.7% | 33.33 → 33.30 ms | 72.19 → 75.45 ms | 13.9 → 13.3 | 131.8 → 130.3 ms | 219 |
| Story dialogue | 28.35 FPS | 27.65 FPS | −2.5% | 33.26 → 33.26 ms | 93.92 → 100.96 ms | 10.6 → 9.9 | 125.2 → 134.7 ms | 4,482 → 4,446 |
| Tutorial battle | 17.55 FPS | 17.27 FPS | −1.6% | 50.20 → 50.20 ms | 169.95 → 152.46 ms | 5.9 → 6.6 | 173.3 → 170.1 ms | 3,644 → 3,652 |

- Known-good/optimized steady windows: title 28.90/28.70 (spikes 57/52), story 28.35/27.65 (spikes 74/82),
  battle 17.55/17.27 (spikes 51/49). Warmup window examples: battle 17.50/16.90 FPS at 50.23/50.35 ms;
  startup #1 17.50–20.20 FPS with 2 shader/pipeline compiles and 709.9–918.5 ms worst frame. Median frame
  times are unchanged (vsync-quantized 33.3 ms title/story, 50.2 ms battle); mean FPS differences of
  −0.7…−2.5% are within run noise and p99 is better for battle. **Conclusion: Release + thin LTO gives no
  measurable FPS speedup**; it is retained as the packaged active runtime for the 15× smaller artifact with
  identical medians and verified visuals, with the known-good binary kept for rollback. No settings
  default changed.
- **Battle profile (steady 20 s, ~3,650 draws/frame)**: GPU ticks 36.9–39.0%, guest idle 18.9–20.7%,
  recorder blocked 0.1%, host copies 1.8–1.9% (7/frame), copy threads 0.0%, recorder syncs 87–88/window,
  write faults 0.2/s, shader/pipeline compiles 0, median 50.20 ms = three 60 Hz vblank intervals, p99
  152–170 ms, worst 170–173 ms. Title: GPU ticks ~70% at 33.3 ms. Story: GPU ticks 2–4% at 33.3 ms. This
  points to GPU/raster work plus three-vblank pacing as the battle limiter — not shader compilation, write
  faults, host copies, or recorder stalls. Build/LTO cannot reduce GPU time. **60 FPS was not reached**
  (battle ~17.3–17.6 FPS / 50.2 ms; title/story ~28–29 FPS / 33.3 ms). The only known large safe-ish lever
  (`FillShaderClear` ~14%) is faulty and stays off; RCAS off (+5.7% story-band, optional) is not enough to
  declare completion; a real internal render-scale path is unavailable for EU (below).
- Earlier same-session perf data retained: perf5 A/B (`logs\perf5-run.txt`, `logs\perf5\summary.txt`):
  vsync=0 −4.2% story FPS, frames_queued=0 −8.3%, readback-off no change (after one transient Windows
  error 1450 guest-memory allocation failure on first start, retry clean at 26.13 vs 26.08 FPS), rcas=0
  +5.7% story FPS (27.57 vs 26.08; steady 29.33/30.05 ms vs 27.33/34.74; default stays on). Two
  known-good story measurement attempts failed transiently early in the run (system `iertutil.dll` access
  violation; Vulkan device lost on queue submit); after a cooldown retry the run and all optimized runs
  completed with 0 faults/errors.
- **FillShaderClear barrier timebox**: reviewed again alongside the canonical order/layout traces; no
  small provably correct fix found; default-off fallback retained (~28.48 vs 33.17 FPS cost).

### 18.3 Manual save correctness and reload

Scripted run on the optimized binary (`save_reload.ps1`, log `logs\savereload2-run.txt`, fresh profile
`logs\savereload2\user`):
- Reached tutorial battle HUD (`display_000`), Options → 7× D-pad down → Cross → “Save to which file?”
  (`display_001`; manual slot 01 highlighted, Autosave row grey/disabled), Cross → “Do you want to save?
  Yes / No” (`display_002`).
- **D-pad left + Cross** confirmed Yes. Frames `display_003`/`display_004` then show slot **01 populated:
  “Stage Prologue / Lv. 42 / Play Time 0:02 / Date 2026/12/20 07:39”**, with the other slots still
  *No Data*. A distinct manual-slot file appeared at that moment:
  `SAVEDATA1\UCSAVEFILE.DATA` (5,109,536 B, mtime 07:39:07.169) plus `SAVEDATA1.sce_sys\icon0.png`
  (22,528 B) and `param.bin` (1,328 B). `GLOBALDATA\UCGLOBALDATA.DAT` (boot/autosave container, 1,671,256 B)
  had hash `6FB01CDB31184E71…` through the slot-list/dialog steps and changed to `8D64D0216536B408…`
  at the confirmation — consistent with the manual save being committed; the slot list is what
  distinguishes manual persistence from `GLOBALDATA` itself.
- Phase 1 had 0 error lines (4,979 stdout lines), stayed alive, was killed cleanly; `VWPORT=0`.
- Phase 2 restarted the runtime with the same user profile and scripted title-menu inputs (in a fresh
  profile the same timing selects Load Game / New Game paths; here the profile has the populated manual
  slot). The capture shows the load transition followed by the saved tutorial-battle HUD state: frames
  `load\display_002..006` are the burning-town battle map with the same objective prompt, units and HUD as
  the saved point (the 7-frame dump series starts with dark/loading frames; `display_002` is the loaded
  battle state). The title/Load Game menu itself fell before the first captured frame in this run because
  the existing-save boot moved to loading sooner, so Load Game selection is evidenced by the restored
  saved state rather than a menu screenshot. Phase 2: 0 error lines, 1,882 stdout lines, clean kill,
  `VWPORT=0`. This supersedes the §17.2 “save/reload not exercised” caveat; multiple slots/long-term
  compatibility remain untested.

### 18.4 Internal render-scale + FSR 1/RCAS assessment

- `render_resolution` exists in the settings shim (`VwGraphics::Resolutions`: native/720p/900p/1800p/4K)
  and `src\probe.c` can set `VW_NEO_MODE`/`VW_INTERNAL_WIDTH/HEIGHT` from `VW_RENDER_SCALE` or
  `render_resolution=` in `vw.ini`.
- However `unicorn_render_size()` calls `unicorn_known_build(app0)`, which returns 0 unless
  `TITLE_ID == CUSA36381` (`APP_VER 01.04` or HK `01.00/VERSION 01.05`); the patch constants in
  `src\unicorn_render_scale.h` (`unicorn_width_imm`/`height_imm`, map-limit and RENDERBUFFER signatures)
  target that eboot's addresses. On EU `CUSA35792` the function returns 0 before any signature check, so
  the game always renders 1920×1080.
- The shadPS4 presenter (`vk_presenter.cpp`) consumes the game's fixed image and only upscales with FSR 1
  when the window is larger than it; on a 1920×1080 display the default 1632×918 window is smaller, so FSR 1
  never activates (and RCAS runs as CAS downscale sharpening). Implementing a real internal render-scale +
  FSR1/RCAS path for EU would require reverse-engineering/patching the EU executable's Pro-mode screen-size
  and target code (as was done for CUSA36381) or a driver-level scene-target scaler, which is out of scope
  here and not done. **No fake render-scale control was added**; the launcher still exposes only the 13
  honest runtime keys, with FSR 1's “window larger than 1920×1080” condition stated in its help text.
  FSR 3.1 remains honestly deferred (no temporal motion vectors/depth/jitter in this 2D pipeline).

### 18.5 Portable runtime + launcher package

- `dist\UnicornOverlordEU-portable\` (built by `.agent\staging\make_portable.ps1`, log
  `logs\portable-build.txt`): **193 files, 143.21 MB**, top level `Launcher.cmd`, `README.md`,
  `PACKAGE-INFO.txt`, `THIRD-PARTY-DLLS.txt`, `licenses\`, `launcher\`, `reference\`, `upstream\`.
  - `reference\uo-shadps4-edition\out\`: optimized `vwport.exe` (8,210,944 B, SHA `AB8B5B51…8314F7`) +
    **102 bundled MSYS2 CLANG64 DLLs** resolved recursively from its import table (SDL3, avcodec-63,
    avformat-63, avutil-61, swscale-10, swresample-7, libc++, libwinpthread-1, libxxhash, libZydis,
    vulkan-1, zlib, iconv, vpx, rav1e deps, …) with `THIRD-PARTY-DLLS.txt` hashes/packages and license
    texts copied into `licenses\dlls\<package>\` where MSYS2 ships them.
  - `launcher\`: `uo_launcher.py` + `web\`. The launcher now skips injecting `C:\msys64\clang64\bin` into
    `PATH` when `SDL3.dll` sits beside the probe executable (same marker as `upstream\run.py`), so the
    development build still picks up CLANG64 while the portable package uses bundled DLLs.
  - `upstream\`: only open-source runtime files (`run.py`, `scripts\`, `src\`, `LICENSE`,
    `README-upstream.md`); no `out`, `user`, `.git`, tests, `boot-linked.bin`.
  - Guard `FORBIDDEN_GAME_DATA_FILES=0`: no PKG, dump, CPK, eboot, saves or `.bin`/`.dat` game data.
- **Workspace-independent test** (`logs\portable-test.txt`): package copied to
  `C:\Users\Smajo\AppData\Local\Temp\opencode\uo-portable-test\UnicornOverlordEU-portable`; all `msys64`
  entries stripped from `PATH` (`MSYS_IN_PATH=` empty). Launcher started there with
  `--game "<workspace>\dump\CUSA35792-base"` and a state dir in the temp folder:
  `probe_found=True` with path inside the temp package, label *shadPS4 edition (built from
  reference/uo-shadps4-edition, white-dome fix)*, `identity_ok=True` (CUSA35792 v01.05); launch PID 2656,
  after 18 s `running=True` with 160 live log lines; Stop `ok=True`, exit code 1 forced kill, `VWPORT=0`,
  no server stderr. Full launch log (557 lines) shows
  `Renderer: shadPS4 (<temp package>\reference\uo-shadps4-edition\out\vwport.exe)`,
  `Game: CUSA35792 v01.05 · <workspace dump>`, `327 HLE symbols`, `ERRORISH=0`.
  (Four attempts were needed only because of harness quoting/typo mistakes before the final successful
  run; no package defect.)
- Remaining portability caveats: the machine still needs Python 3.10+ for the launcher/`run.py`; the
  package keeps the `reference\uo-shadps4-edition\out` relative layout and has not been tested on a clean
  PC without Python/tools installed.

### 18.6 Final checks and remaining caveats

- Re-run upstream Python suite, `build_info.py`, launcher `py_compile`, UI script `node --check`, docs
  hashes, branch/upstream git status, original PKG SHA-256 hashes, placeholder scan and `VWPORT` in
  `logs\final6-*.txt` / `logs\final6-run.txt`. Expected unchanged results: 227 tests with 2 known
  Windows symlink-privilege `WinError 1314` errors and 31 skipped; `build_info.py` exit 0; branch status
  only `M vk_shader_hle.cpp`; original PKGs untouched; no commits.
- Remaining caveats: physical Xbox/DS4 hardware and audible audio unverified; 60 FPS not achieved on Iris
  Xe; FillShaderClear root cause open; FSR 1 not activatable on a 1080p host, FSR 3.1 deferred; EU
  render-scale unavailable; title/Load Game menu frame not captured during reload (loaded state confirmed);
  portable package needs Python on the host and was tested on this machine only.

## 19. Update (session 7): verified CUSA36381 → CUSA35792 map, native EU runtime, mouse/keyboard menus and launcher

### 19.1 CUSA36381 v01.04 reference: inventory, merge, native validation

- Newly supplied original Asia packages in `dump/` were inventoried read-only:

  | Package | Size (bytes) | SHA-256 | `orbis info` identity |
  | --- | --- | --- | --- |
  | `1. Unicorn Overlord-CUSA36381_v1.01.pkg` | 8,038,449,152 | `7F19A054A89E422276504D218101747E033511EDA92FB0BEC5E8B9E7416C8877` | `CUSA36381`, app_version `01.00`, package_version `01.01`, GD base, title 聖獸之王 |
  | `2. Unicorn Overlord-CUSA36381_A0104-V0100_[EN-patch].pkg` | 1,030,356,992 | `259AF1964CF9AC756D4E607A50E4883B6D8410CE79DF6C70D875C3F759814C07` | `CUSA36381`, app_version `01.04`, cumulative Patch, title "Unicorn Overlord EN Patch" |

  Original EU packages remained unchanged (`F5EC5DB057A9CDF86DDBFA01ED4EC0AC47A35FF98BF6429D5604AEF8EEE15C58`,
  `0B0FDF401CF77303A0004EFA6F0046F1C27402123B4B535DBAE867D753E85B9D`). Both CUSA36381 PKGs were left untouched.
- Extraction/merge: `orbis extract` produced the 46-file base dump (only `sce_sys/license.info` skipped: no
  decryption key for slot 2). `orbis install --merge` aborted on Windows only because the update carries
  `Unicorn_CN.cpk` while the base has `Unicorn_CN.CPK` (`error: case or file/directory conflict`); both paths
  are the same case-insensitive file as documented by upstream. The update was extracted to its own
  `dump/CUSA36381-update` folder (38 files, exit 0) and all 38 files were overlaid onto `dump/CUSA36381-v0104`
  (36 replacements + 2 additions in dry-run terms; one case-equivalent replacement). The merged
  `eboot.bin` is 23,395,164 bytes, SHA-256
  `DE8E4970AE6AB39278BD61CD7818D7844ADF934E1909E1356476A28D239414C4` — the supported CUSA36381 v01.04
  backport build; param.sfo `TITLE_ID=CUSA36381`, `CONTENT_ID=HP0177-CUSA36381_00-UNICORNOVERLORD0`,
  `APP_VER=01.04`, `VERSION=01.00`.
- Native reference validation (main upstream v1.8.0 runtime, `re-cusa36381/out` prepared + linked):
  `--check-imports` = 0 missing (exit 0, 160 HLE symbols); bounded native run installed all 29 graphics
  entries, translated 1,728 shaders (0 failed), added 11 PC Options rows and Exit Game entries, attached the
  v01.04 mouse cursor hook, loaded 25 button-icon groups, and rendered warning/disclaimer frames
  (`logs/cusa36381-native/`); no error/fatal/STOP lines and no leftover process.

### 19.2 Reproducible EU (CUSA35792 v01.05) executable map

- Prepared relocation-applied Ghidra ET_EXEC images for both builds (`re-cusa36381/re/eboot_ghidra.elf` SHA-256
  `7d40cbae…e8433b39`; `run-eu/re/eboot_ghidra.elf` SHA-256 `9a8cfd6f…71d7cc`; flat sizes `0x1603208` and
  `0x1603210`). Both have 720 imports (480 named / 240 unnamed); the normalized, order-independent import
  table hash is identical (`c0f43cabaa38313129e0026ac0f962cc20ea99d1141fe2342b2808da6e226da8`).
- Unique exact anchors (step `0x2000`, 32-byte runs; local-window optimization in the final generator) plus
  local 80-byte scoring map each site; every site pattern is a byte-masked signature grown from the v01.04
  bytes until it occurs exactly once in **both** flat images. Ambiguous/missing/wrong-address/non-unique sites
  are refused; no blind constant offset is applied.
- **Machine-readable map:** `upstream/tools/re/eu_cusa35792_map.json` (`unicorn-overlord-eu-map/1`),
  generated by `upstream/tools/re/build_eu_map.py` and validated by `upstream/tools/re/eu_map_tool.py`:
  - **128 sites**, all unique in old and new: `native_renderer=29`, `render_resolution=13`, `aspect_ratio=24`,
    `options_rows=9`, `button_icons=1`, `exit_game_menu=30`, `mouse_cursor=11`, `gameplay_patches=8`,
    `text_wrap=3`.
  - **33 relations** (call/RIP-relative targets), **3 BSS globals** (`battle_manager` old `0x234eec0` → EU
    `0x234eee0`; `field_manager` old `0x234eed0` → EU `0x234eef0`; exit title flag old `0x21d7500` → EU
    `0x21d7520`), **41 verified address ranges**.
  - All 29 Gnmx renderer entries pass the `prologue_bytes()` rule and are byte-identical over the first 16
    bytes; render-scale/map-limit immediates, aspect/ultrawide data and RIP loads, 44/44 Options-screen checks,
    Exit Game builders/checks/menu sites, speech-bubble call/target and gameplay patch sites were checked
    before integration. The mouse vtable is unchanged at `0x15012d0`; slot 4 qword at `0x15012f0` is
    `0x4575d0` in EU (old `0x4569b0`). The battle-timer vtable stays at `0x1569bd8`; the TSV row
    `0x1569bd8→0x1569bb0` was a false match and is explicitly excluded with `text_language` (no verified EU
    row; EU capability `text_language` is false).
- Reproducibility checks (`logs/cusa36381-re/`): `eu-map-validation.log` — `RESULT: PASS`, ranges 41/41,
  imports 720/720 matching hash, sites 128/128 unique (0 ambiguous/missing/wrong-address), relations 33/33,
  globals 3/3, excluded 2/2 valid; `eu-map-tests.log` — 15 tests OK (synthetic rejection tests + real-ELF
  validation); `eu-map-regenerate.log` — regeneration from only the two ELFs and the old-address seed list
  writes a semantically equal map (`REGEN_EQUAL True`: 128 sites, 33 relations).
- Integration: `upstream/src/unicorn_build.h` now selects `UNICORN_EU0105` and the 41 EU ranges through
  `unicorn_address()`; `upstream/src/probe.c` accepts `CUSA35792` APP_VER `01.05`;
  `upstream/src/unicorn_mouse.h` adds `{"Europe 01.05", 0x4575d0, 0x234eee0, 0x234eef0}`;
  `upstream/tests/test_build.c` asserts the EU mappings and checks HK/EU text-language expectations
  separately. Independent review found the unverified text-language range row; it was removed (42→41 ranges,
  map regenerated), and `game_profiles.py` now documents that `gameplay_patches` means the verified in-engine
  gameplay options (True Zenoiran, Battle Preview, Battle Timer Freeze), while external XML/Switch gameplay
  mods remain CUSA36381-only.

### 19.3 Native EU runtime and capability gating

- Rebuilt `upstream/out/vwport.exe` from source (MSYS2 CLANG64, `bash build.sh`, exit 0):
  12,074,496 bytes after the final verified 41-range table; the build was then rebuilt once more with the
  menu mouse-reversal residual fix (§19.4), producing the final verified binary 12,074,496 bytes, SHA-256
  `CF201F0CA3D1A81A0267C21F1F4F55A87FA91CCD882D291BAA0547367ABAE7C6`. `--check-imports` exit 0 /
  `Imports: 0 missing` for both EU and CUSA36381 (final binary); `tests/test_build.c` compiled with
  `-Werror` and ran `build: ok`; `tests/test_pad.c` compiled with `-Werror` and passed.
- `upstream/scripts/game_profiles.py`: EU profile renderer is `native`, hooks `verified`; EU verified features
  are `render_resolution`, `aspect_ratio`, `options_rows`, `button_icons`, `exit_game_menu`, `mouse_cursor`,
  `gameplay_patches`; `text_language` stays unavailable (EU ships EN/FR/IT/DE/ES; no Asia text-language
  archives). `upstream/scripts/patches.py`: EU eboot SHA-256 `ddb096891…d02f` added to `SUPPORTED_EBOOTS`;
  gameplay tuple filtering excludes the HK executable by position for any tuple length.
- Earlier bounded EU native boot (`logs/eu-native-probe/`): 29 graphics entries hooked, 1,728 shaders
  translated in 3.8 s, 98 pipelines compiled ahead, `Mouse: ... (Europe 01.05)`, Options 11 rows, Exit Game,
  25 button-icon groups, ATLUS/CRIWARE frames clean, no error/STOP/fatal lines; stderr only the non-fatal
  low-Windows-commit-headroom advisory.

### 19.4 Input: mouse, wheel, keyboard menus and last-device prompts

- Reference inspection: the CUSA36381 native main runtime has no generic menu hit-test API; it maps mouse
  left/right globally to Cross/Circle and moves the game's own `UcStCursor` glove on the battle map. The EU
  build reproduces that behavior with the mapped vtable/update/globals (`Mouse: the battle map cursor follows
  the mouse (Europe 01.05)`), and adds pointer-directed menu navigation on top.
- **Honest limitation:** no reliable generic UI hover/hit-test hook was established from the matched code.
  Menu mouse navigation is therefore **pointer-directed D-pad pulses, not direct hit-testing**; the battle map
  keeps direct game-cursor movement and click selection. Relative mouse motion (and wheel notches) become
  one-sample D-pad pulses with a release cooldown; axis choice follows dominant accumulated motion. Tests and
  launcher text say this explicitly.
- Tunables (`runtime_pad.c`; environment or `VW_CONFIG` INI keys): `VW_MENU_MOUSE_THRESHOLD` /
  `menu_mouse_threshold` (default 14 points at a 918-high window, clamp 4–80),
  `VW_MENU_REPEAT_MS` / `menu_mouse_repeat_ms` (default 80 ms, clamp 20–500),
  `VW_MENU_WHEEL_REPEAT_MS` / `menu_wheel_repeat_ms` (default 70 ms, clamp 20–500). Threshold scales by the
  focused window logical height / 918, so the same pointer motion produces consistent steps at 1632×918 and
  1920×1080. Relative pulses avoid absolute letterbox-coordinate hit-test errors; the battle cursor uses the
  game camera/`vwgpu_image_stretched()` transform.
- Keyboard/mouse: arrows emit D-pad outside the battle map (menus) and right stick while the glove cursor is
  active; WASD drives left stick; Space/left-click = Cross, Left Shift/right-click = Circle; Enter = Options;
  F1 toggles the keyboard legend. Button icons: explicit `playstation`/`xbox`/`nintendo`/`keyboard`, else
  AUTO follows the last active input device; keyboard/mouse uses Xbox-letter prompts (game has no keyboard
  sprite set) and disconnected controllers fall back to Xbox letters. Style/device updates poll at 500 ms and
  activity thresholds ignore resting-stick noise to avoid prompt flicker. Focus loss/overlay capture clear
  motion/wheel accumulators; map-cursor motion and menu motion never double-consume; the focus click waits
  for release.
- Reversal residual fix: during title probing, reversing mouse direction with a fractional step still queued
  on the same axis could overshoot a menu item (at the title this could land on **Exit Game**). `apply_menu_input()`
  now clears the queued residual on an axis when new motion reverses direction, so equal down/up movement returns
  to the same item. Rebuilt; `tests/test_build.c` → `build: ok`, `tests/test_pad.c` → PASS.
- Relative-motion note: because relative mouse motion maps to menu D-pad steps, an OS cursor warp while a menu is
  focused (e.g. a harness calling `SetCursorPos`, RDP pointer relocation) is reported by SDL as relative motion and
  moves the menu; physical mouse motion is relative and is the intended input. Final probes park the pointer before
  launch and use brief key taps; superseded debug-probe folders are explained in `logs/session7/SUPERSEDED-PROBES.txt`.
- Unit tests: `tests/test_pad.c` compiled with `-Werror` and passed (`logs/cusa36381-re/pad-test.log`,
  `PASS: ... mouse menu, wheel, button icons`); it covers mouse pulse/release, wheel up/down, explicit icon
  env values, prior touch/gamepad/overlay/scripted-mouse assertions. Scripted `VW_PAD_FILE` adds `wheel=±n`
  and reuses `mouse=dx,dy` for menu pulses when the map is inactive.

### 19.5 Runtime verification

- **Final native exe used:** 12,074,496 bytes, SHA-256 `CF201F0CA3D1A81A0267C21F1F4F55A87FA91CCD882D291BAA0547367ABAE7C6` (built after the menu mouse-reversal residual fix). All final verification below uses the native `upstream/out/vwport.exe`; the fixed shadPS4 fallback binary was left untouched.
- **1632×918 title + real OS/SDL input** (`logs/session7/titleverify1632b/`, 15 frames `output_000..014`; log `logs/session7/titleverify1632b-output.txt`):
  - Windowed `1632x918`; `FOCUS True True` (foreground == target HWND), client rect `144,51,1632,918`. Frame `000` is the title with **New Game** highlighted and **Exit Game** visible.
  - Real OS keys: Arrow Down → **Load Game** (`001`), Arrow Up → **New Game** (`002`); WASD `S`/`W` → Load Game/New Game (`003`/`004`).
  - Real OS mouse/wheel: relative `+30` points → **Library** (`005`, two 14-point D-pad steps), `-30` → **New Game** (`006`, reversal residual cleared); wheel down/up → Load Game/New Game (`007`/`008`). Three Arrow Downs then real left click opens the **System** submenu (Options / License Details / Credits, `009`); real right click returns to the title with System highlighted (`010`).
  - Focus loss/recovery: minimize/restore, foreground restored (`RESTORED True`); `011` restored title, Arrow Down (`012`) moves to **Exit Game** — no stuck button or phantom action. F1 toggled the full **1632×918** keyboard legend desktop screenshot (`shots/desktop_f1.gdi.png`, nonblack: mean 120.99 / 35,619 colors) showing the complete key table and the mouse/battle-map/legend hints; `desktop_f1_off.gdi.png` restores the title (mean 139.59; MAE diff 81.38). PrintWindow and DXGI desktop captures were also nonblack at this windowed size. `Runtime: active input: keyboard/mouse (Xbox-letter prompts)` and `Runtime: button icons: Xbox` each logged once (no flicker); `Button icons: 25 button groups in Interface_Button.mbs`; `KILLED`, `VWPORT=0`; 0 error/STOP/fatal lines.
- **1632×918 full scene flow** (`logs/session7/scenes1632/`, 36 frames `output_000..035`, all 1632×918; log `logs/session7/scenes1632-output.txt`): `Window: Windowed`, `Window: 1632x918 on windows`, `CLIENT_RECT 144,51,1632,918`, `FOCUS True True`.
  - Title (`000`, New Game) → Arrow Down (`001`, **Load Game**) → Arrow Up (`002`, New Game) → relative mouse `+30` (`003`, **Library**, two 14-point D-pad steps) → mouse `-30` (`004`, **New Game**) → F1 on/off title frames (`005`/`006`) → New Game loading (`007`, black transition) → garden/burning-town prologue dialogue (`008`–`017`; `011` Josef/Ilenia at the fountain) → **tutorial battle HUD** (`018`–`022`: blue night town map, "Select Ilenia's unit with LS…" prompt, minimap/units, no white dome) → battle-map mouse down (`023`), right (`024`), left click (`025`) → **Stage Menu** (`026`: Unit Overview/Character List/Stage Conversations/Library/System/Return to Overworld/Restart Stage/Save) → Arrow Down (`027`), wheel (`028`), right-click close (`029`).
  - Save flow: in-battle Options → **“Save to which file?”** slot list (`030`; Autosave + slots; wheel `031`→`032`), **“Do you want to save?” Yes/No** (`033`), confirm (`034`) and populated slot 01 (`035`: *Stage Prologue*, Lv. 42, Play Time 0:04, 2026/12/20 11:01). Saved files: `SAVEDATA1/UCSAVEFILE.DATA` 5,109,536 B SHA-256 prefix `8004018CC4DF7191`; `GLOBALDATA/UCGLOBALDATA.DAT` 1,671,256 B prefix `266AE695A4085A9B`; mtime 11:01:55; `ALIVE_AT_END=True`, `KILLED`, `VWPORT=0`; 0 error/STOP/fatal lines; stderr only low-commit-headroom.
  - Battle-map mouse at the real 1632×918 view: `Mouse: moved 0 241 points (camera, 1632x918 view) -> cursor -2414.9 3208.6` and `Mouse: moved 377 0 points (camera, 1632x918 view) -> cursor -2029.9 3208.6`.
  - `-TitleOs` F1 desktop shots (`shots/desktop_f1.png` mean 123.56 / 37,375 colors; `desktop_f1_off.png` mean 142.01; diff 23.87) are nonblack and show the keyboard legend over the title. Representative native captures (frame dumps/scripted input included; not a benchmark): title 59–60 FPS (startup window 31.3 FPS with one 766.3 ms frame), story/dialogue ~58–60 FPS (~3,700–4,500 draws/frame; replay ~1.2–2.6 ms, GPU wait ~0.005 ms), tutorial battle 27–30 FPS (~3,650–4,170 draws/frame; replay ~3.2–3.9 ms, GPU wait ~12.4–14.9 ms). Rings peak 441.6 MiB (transient 2 overflow early, then 0); 0 textures replaced; stderr only low-commit-headroom.
- **1632×918 save → reload** (`logs/session7/reload1632/`, 8 frames `output_000..007`; log `logs/session7/reload1632-output.txt`): `Window: Windowed`, `Window: 1632x918 on windows`, `FOCUS True True`. Title with save (`000`, **Continue** default; menu Continue/New Game/Load Game/Library/System/Exit Game) → two real OS Arrow-Down presses (80 ms each) highlight **Load Game** (`001`) → Cross opens **“Load which file?”** with slot 01 populated (`002`: Stage Prologue, Lv. 42, Play Time 0:04, 2026/12/20 11:01) → Cross opens **“Load?” Yes/No** (`003`) → Left selects Yes + Cross confirms → **“Now Loading…”** (`004`, near-black) → restored **saved tutorial-battle HUD** (`005`–`007`: blue town map, “Select Ilenia's unit with LS, then select Valmore's unit to move to them.”). Slot file `SAVEDATA1/UCSAVEFILE.DATA` kept SHA-256 prefix `8004018CC4DF7191` and mtime 11:01:55.193 unchanged; `GLOBALDATA` was rewritten by the game (`95FBAFB01603D62A`, 11:05:06.687). `KILLED`, `VWPORT=0`, 0 error/STOP/fatal lines; stderr only low-commit-headroom.
- **1920×1080 borderless title + real OS/SDL input** (`logs/session7/titleverify1920c/`, 15 frames `output_000..014`; log `logs/session7/titleverify1920c-output.txt`): `Window: Borderless`, `Window: 1920x1080 on windows`, `CLIENT_RECT 0,0,1920,1080`, `FOCUS True True` (foreground == target HWND). Frame `000` title with **New Game** highlighted and Exit Game visible; Arrow Down → **Load Game** (`001`), Arrow Up → **New Game** (`002`); WASD `S`/`W` → Load Game/New Game (`003`/`004`); relative mouse `+30` → **Library** (`005`, two scaled D-pad steps at ~16.5-point threshold), `-30` → **New Game** (`006`, reversal residual cleared); wheel down/up → Load Game/New Game (`007`/`008`); three Arrow Downs + real left click opens the **System** submenu (Options / License Details / Credits, `009`); right click returns to the title with System highlighted (`010`). Minimize/restore → `RESTORED True`; restored title (`011`), Arrow Down (`012`) moves to **Exit Game** with no stuck button. `Runtime: active input: keyboard/mouse (Xbox-letter prompts)` and `Runtime: button icons: Xbox` each logged once; `KILLED`, `VWPORT=0`; 0 error/STOP/fatal lines. F1 legend at 1920×1080: F1 toggled the keyboard legend; the separate 1920×1080 borderless desktop capture (`logs/session7/f1shot1920c/shots/desktop_f1.png`, nonblack, mean 121.76 / 38,091 colors) shows the complete keyboard-overlay panel and mouse/battle-map notes over the title, while `desktop_f1_off.png` restores the title (mean 140.83; MAE diff 26.68; `FOCUS True True`). On this Intel/Vulkan full-screen borderless flip-model surface, GDI `CopyFromScreen`, `PrintWindow` and a duplicate-at-capture-time DXGI attempt returned black; the working method holds a Desktop Duplication session open across game start (keeping DWM composed), releases it, then takes fresh DXGI Desktop Duplication frames (diagnostic `dxgishot.cpp`, not part of the port). In windowed mode GDI, PrintWindow and DXGI all capture normally.
- **1920×1080 borderless full scene flow** (`logs/session7/scenes1920/`, 36 frames `output_000..035`; log `logs/session7/scenes1920-output.txt`): `Window: Borderless`, `Window: 1920x1080 on windows`, `CLIENT_RECT 0,0,1920,1080`, `FOCUS True True`.
  - Title (`000`, New Game highlighted) → Arrow Down (`001`, **Load Game**) → Arrow Up (`002`, New Game) → relative mouse `+30` (`003`, **Library**, two D-pad steps) → mouse `-30` (`004`, **New Game**, reversal-residual fix returns to the same item) → F1 on/off title frames (`005`/`006`) → New Game loading (`007`, black transition) → garden prologue dialogue (Josef/Ilenia, `008`–`017`) → **tutorial battle HUD** (`018`–`022`: blue night town map, "Select Ilenia's unit with LS…" prompt, minimap/units, no white dome) → battle-map mouse down (`023`), right (`024`), left click (`025`) → **Stage Menu** (`026`: Unit Overview/Character List/Stage Conversations/Library/System/Return to Overworld/Restart Stage/Save) → Arrow Down (`027`), wheel (`028`), right-click close (`029`).
  - Save flow: in-battle Options → **“Save to which file?”** slot list (`030`; Autosave + slots, wheel `031`→`032`), **“Do you want to save?” Yes/No** (`033`), confirm (`034`) and populated slot 01 (`035`: *Stage Prologue*, Lv. 42, Play Time 0:04, 2026/12/20 10:22). Saved files: `SAVEDATA1/UCSAVEFILE.DATA` 5,109,536 B SHA-256 prefix `31FAE4903B189867`; `GLOBALDATA/UCGLOBALDATA.DAT` 1,671,256 B prefix `38965AF4A1EF5D53`; mtime 10:22:45; `ALIVE_AT_END=True`, `KILLED`, `VWPORT=0`; no error/STOP/fatal lines; stderr only the non-fatal low-commit-headroom advisory.
  - Battle-map mouse at the real 1920×1080 view: `Mouse: moved 0 242 points (camera, 1920x1080 view) -> cursor -2414.9 3165.6` and `Mouse: moved 376 0 points (camera, 1920x1080 view) -> cursor -2088.5 3165.6`.
  - Representative native captures at 1920×1080 (frame dumps/OS input included; not a benchmark): title/startup 50–52 FPS (one 769.5 ms startup frame), story/dialogue ~58–60 FPS (replay ~1.4 ms, GPU wait ~0.006 ms per frame), tutorial battle/menu/save windows 20–32 FPS (mostly 26–32; replay ~7–11 ms, GPU wait ~8–10 ms). All 36 frames are 1920×1080; only loading/transition frames are black/near-black (`007`, `016`). The `-TitleOs` GDI `CopyFromScreen` F1 desktop shots in this full-screen borderless run are black (flip-model capture limitation; the actual 1920×1080 F1 legend is shown in the separate `f1shot1920c` desktop capture above, and the 1632×918 overlay in `titleverify1632b`). No white dome or renderer error.
- **1920×1080 save → reload** (`logs/session7/reload1920/`, 8 frames `output_000..007`; log `logs/session7/reload1920-output.txt`): `Window: Borderless`, `Window: 1920x1080 on windows`, `FOCUS True True`. Title with save (`000`, **Continue** highlighted; menu Continue / New Game / Load Game / Library / System / Exit Game) → two real OS Arrow-Down presses (80 ms each) highlight **Load Game** (`001`) → Cross opens **“Load which file?”** with slot 01 populated (`002`: Stage Prologue, Lv. 42, Play Time 0:04, 2026/12/20 10:22) → Cross opens **“Load?” Yes/No** (`003`) → Left selects Yes + Cross confirms → **“Now Loading…”** (`004`) → restored **saved tutorial-battle HUD** (`005`–`007`: blue town map, “Select Ilenia's unit with LS, then select Valmore's unit to move to them.”). The slot file `SAVEDATA1/UCSAVEFILE.DATA` kept SHA-256 prefix `31FAE4903B189867` and mtime 10:22:45.047 unchanged; `GLOBALDATA` was rewritten by the game (`280181FB2EF396F1`, 10:39:07.717; session metadata). `KILLED`, `VWPORT=0`, 0 error/STOP/fatal lines; stderr only low-commit-headroom.

### 19.6 Launcher: native default with explicit fixed shadPS4 fallback

- `launcher/uo_launcher.py`: 17 settings (13 existing + `renderer`, `render_resolution`, `aspect_ratio`,
  `button_icons`); `render_resolution` omits experimental 1440p, `aspect_ratio` covers 16:9/21:9/32:9/16:10,
  `button_icons` accepts empty Auto; `UNAVAILABLE` now lists only two real limits (text language switch; direct
  generic menu hover/hit-testing vs pointer-directed D-pad navigation); keyboard defaults updated to 13 rows.
  Probe selection defaults to `upstream/out/vwport.exe`, `VW_RENDERER=native`; `renderer=shadps4` explicitly
  selects the fixed `reference/uo-shadps4-edition/out/vwport.exe` (`VW_RENDERER=shadps4`); `--probe` is a
  shadPS4-fallback override; CLANG64 PATH is prepended for any selected probe lacking adjacent `SDL3.dll`;
  `VW_ALLOW_OTHER_EBOOT` is no longer set.
- Web UI (`launcher/web/`): probe pill `native · EU hooks verified`, launch hint/footer explain native default
  + shadPS4 fallback in Settings, limits heading "Europe build limits".
- Verification: backend/HTTP smoke 34 PASS / 0 FAIL (`logs/launcher-smoke-native.txt`: defaults, 17 keys,
  empty choice, invalid renderer rejection, native/fallback launch_command and PATH, missing-native error,
  capabilities, `/api/status`, `/api/settings`, `/api/reset-settings`, `/`, `/api/logs`); real-Edge UI QA
  46 PASS / 0 FAIL, 13 screenshots (`logs/ui-qa.txt`, `logs/ui-qa/`), launch log confirms native
  `upstream\out\vwport.exe`, `160 HLE symbols`, `Options: 11 PC rows added`, `Exit Game: added`, vw.ini
  loaded, Stop clean; no leftover server/vwport. `py_compile` and `node --check` clean; mirrored to
  `.agent/staging/launcher/`.

### 19.7 Final gates, reviewer, evidence and caveats

- **Independent review:** Earlier session-7 reviews found no Critical/Major issues: the map/input review's one Minor (the unverified EU text-language candidate range) was removed (42→41 ranges; `text_language=false`) with tests/validation rerun; the launcher/requirements review confirmed native default, explicit shadPS4 fallback, 17 settings, empty `button_icons` choice, PATH handling, `--probe` fallback override, honest pointer-directed-D-pad wording, no fake FSR 3.1/fast-math, preserved white-dome fix, and honest gameplay/text-language wording (only low-risk nonblocking label/PATH notes). A final independent read-only review (different model family, two passes) of the menu-reversal residual fix, the corrected 1632/1920 reload evidence and harness scripts, `make_portable7.ps1`/`portable_test7.py`, the final package, and these docs found **no Critical/Major issues**; it confirmed the reversal fix is minimal/correct and the corrected reload evidence/docs match. Two Minor findings were fixed: (a) `portable_test7.py`'s log-content checks previously read the mid-run locked `last_run.log` and printed empty hits; it now re-reads the launch log after Stop and the temp-package test was rerun with real `Renderer: native (experimental)` / 160 HLE / 29-hooks and `Renderer: shadPS4` / 327 HLE log hits; (b) the optional unresolved `rav1e.dll` entry in the DLL import audit is now noted in the package README. Review record: `logs/review7.txt`.
- **Final gates** (`logs/final7-gates.txt`, `logs/final7-tests.txt`, `logs/final7-build-info-eu.txt`): upstream Python suite ran **245 tests** with only the 2 known Windows symlink-privilege `WinError 1314` errors (both error lines are `WinError 1314`; 31 skipped; `TESTS_EXIT=1` is expected for those environmental errors); `build_info.py` on `dump/CUSA35792-base` exited 0 reporting `Renderer: native (code hooks: verified)`, `PC options available: render_resolution, aspect_ratio, options_rows, button_icons, exit_game_menu, mouse_cursor, gameplay_patches`, `PC options unavailable: text_language`; launcher `py_compile`, `node --check app.js` and `node --check ui_smoke.mjs` exit 0 and the staging launcher mirror equals the repo files. Final native exe 12,074,496 B SHA-256 `CF201F0CA3D1A81A0267C21F1F4F55A87FA91CCD882D291BAA0547367ABAE7C6`; preserved fixed fallback `AB8B5B510BFF013E2A4FA86A65549426BF125D994BD336133E379FB9918314F7` (8,210,944 B) and rollback `C37B216013AE5747DDB98C21ADDA5007D404CA25F77308E50CB6F969CD6743A8` (124,222,464 B) unchanged; original EU PKGs unchanged (v1.00 `F5EC5DB057A9CDF86DDBFA01ED4EC0AC47A35FF98BF6429D5604AEF8EEE15C58`, v1.05 `0B0FDF401CF77303A0004EFA6F0046F1C27402123B4B535DBAE867D753E85B9D`) and supplied CUSA36381 packages unchanged (hashes in §19.1, recomputed in gates). `upstream` HEAD `55dc923` unchanged with no commits and only the expected working-tree changes; `reference/uo-shadps4-edition` HEAD `07663d7` status only `M gpu/shadps4/video_core/renderer_vulkan/vk_shader_hle.cpp` (+11/−1, `1 file changed, 11 insertions(+), 1 deletion(-)`). No stale `vwport`/`pad-test` processes. `--check-imports` on the final exe for EU and CUSA36381: exit 0, `Imports: 0 missing`, `SDK 0x05050001`, 160 HLE symbols (`logs/cusa36381-re/final7-check-imports-{eu,cusa}.log`).
- **Portable package** (`dist/UnicornOverlordEU-portable/`, 283 files, ~269.87 MB, no game data): default `upstream\out\vwport.exe` (native EU, 12,074,496 B, SHA-256 `CF201F0C…E7C6`) + 84 bundled CLANG64 DLLs; explicit fallback `reference\uo-shadps4-edition\out\vwport.exe` (SHA-256 `AB8B5B51…8314F7`) + 102 DLLs (102 unique); current native-default launcher + web UI (`uo_launcher.py` 37,947 B, web files); upstream `run.py`/`scripts`/`src`/GPL license; EU docs, `re-README.md` + `eu_cusa35792_map.json`; `PACKAGE-INFO.txt`, `THIRD-PARTY-DLLS.txt`, licenses. Guard `FORBIDDEN_GAME_DATA_FILES=0` (no PKG/dump/CPK/eboot/saves/boot-linked). External-temp test (`logs/portable-test7.txt`, temp launch logs `portable-test7-{native,fallback}-launch.log`): package copied to `%TEMP%\opencode\uo-portable-test7\UnicornOverlordEU-portable` with all MSYS2 entries stripped from `PATH` (`MSYS_IN_PATH_ENTRIES=0`; both `*_ENV_PATH_HAS_MSYS=False`). Packaged launcher `App` imported from the temp package; native probe resolved to temp `upstream\out\vwport.exe` (*native EU build (verified code hooks; shadPS4 fallback available)*), fallback probe resolved to temp `reference\…\out\vwport.exe` (*shadPS4 edition (built from reference/uo-shadps4-edition, white-dome fix)*); dump validated `CUSA35792 01.05` (`eboot` SHA-256 `ddb09689…be2d02f`); caps report native verified hooks with all verified options true and `text_language=false`; default renderer `native`. Native launch (pid 21336) was alive after 30 s with log `Renderer: native (experimental) (…temp…\upstream\out\vwport.exe)`, `GPU: window and Vulkan presenter ready; SDK 0x05050001, 160 HLE symbols`, `Options: 11 PC rows added to System > Options`, `Exit Game: added to the title menu and the System menus`, `Native: renderer (experimental), 29 graphics library entries hooked`, and active frame stats; the full 557-line launch log was re-read after Stop (0 error-like lines); Stop returned `{ok: true, stopped: 21336}` and the process was not running afterwards. Switching `renderer=shadps4` selected the temp packaged fallback: launch (pid 15448) alive after 20 s with `Renderer: shadPS4 (…temp…\reference\uo-shadps4-edition\out\vwport.exe)` and `GPU: window and Vulkan presenter ready; SDK 0x05050001, 327 HLE symbols`; the full 551-line log was re-read after Stop (0 error-like lines); Stop returned `{ok: true, stopped: 15448}`, not running afterwards; renderer reset to `native`; `PORTABLE_TEST7_DONE`. Final package runtimes/launcher hashes equal the workspace binaries; Python 3.10+ remains a host requirement and this was tested on this machine only.
- **Evidence:** `docs/evidence/session7-native-eu/` contains the map/build/import logs, contact sheets + key title/scene/save/load frames for 1632×918 and 1920×1080, both F1 legend captures (1632 GDI; 1920 held-then-fresh DXGI), launcher/portable/final logs, and `SUPERSEDED-PROBES.txt`. Raw logs remain under `logs/session7/`, `logs/cusa36381-re/`, `logs/`. Debug probes superseded by the clean final harness (in-session `SetCursorPos` warps, long scripted D-pad holds, pre-fix `scenes1920`, black full-screen GDI/PrintWindow/DXGI captures) are documented in `logs/session7/SUPERSEDED-PROBES.txt` and are not cited as final evidence. The corrected reload path is: title with save lists Continue (default), New Game, Load Game, Library, System, Exit Game; two 80 ms OS Arrow-Down presses highlight Load Game; Cross → “Load which file?” → Cross → “Load?” Yes/No; Left (Yes) + Cross confirms → Now Loading → restored tutorial-battle HUD; the slot file hash is unchanged while `GLOBALDATA` metadata is rewritten by the game.
- **Caveats:** (1) menu mouse navigation is pointer-directed D-pad pulses, not direct hover/hit-testing; the battle map uses the native glove cursor; OS cursor warps over a focused menu (e.g. `SetCursorPos`) are reported as relative motion. (2) Keyboard/mouse prompts use Xbox-letter sprites plus the F1 legend; the tutorial's own stick icon shows `LS` (keyboard mappings: WASD left stick, arrow keys right stick). (3) Text-language switching is unavailable for the EU dump (`text_language=false`; the unverified candidate range was rejected). (4) Physical controller hardware and audible audio quality are unverified. (5) FSR 3.1 is deliberately not offered; FSR 1 only applies when the window is larger than 1920×1080. (6) Native performance captures are representative (OS input/frame dumps included), not a benchmark; fixed shadPS4 fallback steady-state remains ~28–29 FPS title/story and ~17–20 FPS battle, and 60 FPS is not claimed met. (7) Full-screen-exclusive minimize/restore was not used for final 1920 evidence (a fullscreen probe construct exited during that step); borderless 1920 was verified. GDI/PrintWindow/fresh-DXGI capture of the full-screen borderless flip-model window returns black on this machine; 1920 F1 capture uses the diagnostic held-then-fresh Desktop Duplication method, windowed capture works with GDI. (8) The portable package needs Python 3.10+ and contains no game data.

## 20. Update (session 8): native battle performance, frame-generation assessment, Rust launcher, RecompLauncher manifest, clean release

### 20.1 Matched steady battle benchmarks (native EU)

Method: the verified saved tutorial-battle profile was copied per run (`logs\session7\scenes1632\user\savedata`; source saves never modified), 1920×1080 borderless window, identical load path (title with save → two OS ArrowDown → Load Game → slot 01 → Load? Left+Cross), 15 s warmup excluded, 35 s measured, one confirmation frame before warmup, no periodic dumps/inputs during measurement. `VW_FRAME_STATS=1` now prints per-window mean FPS/ms, median, p99, 1% low FPS and worst frame (`upstream\gpu\platform\video_out.cpp`, `NoteFlip`; diagnostic only). Six configs plus one final-exe confirmation were run (`logs\bench7\*-output.txt`; aggregate `logs\bench7\aggregate8.txt`): each row aggregates 7 measured 5 s windows. "Worst p99" is the largest per-window p99; "worst frame" is the largest single frame in any measured window.

| Config (1920×1080 borderless) | Mean FPS | Mean ms | Median ms | p99 ms | Worst p99 (ms) | 1% low avg / min | Worst frame (ms) |
|---|---:|---:|---:|---:|---:|---:|---:|
| Native 1080p (Release -O3 + thin LTO) | 34.56 | 28.94 | 33.06 | 35.13 | 49.62 | 27.3 / 20.2 | 83.2 |
| 900p (1600×900) + FSR1 + RCAS (Release + LTO) | 34.71 | 28.81 | 33.03 | 35.50 | 50.35 | 26.3 / 19.9 | 133.5 |
| **720p (1280×720) bilinear, no FSR1 (Release + LTO)** | **45.26** | **22.10** | **16.88** | **34.97** | 132.89 | 24.5 / 7.5 | 149.2 |
| 720p + FSR1 EASU + RCAS (Release + LTO) | 38.07 | 26.27 | 32.32 | 36.69 | 117.24 | 23.0 / 8.5 | 133.4 |
| 540p (960×540) + FSR1 + RCAS (Release + LTO) | 39.80 | 25.13 | 17.02 | 36.17 | 116.17 | 23.1 / 8.6 | 133.4 |
| 720p + FSR1 + RCAS (RelWithDebInfo -O2 -g, no LTO) | 38.53 | 25.95 | 32.26 | 36.68 | 66.78 | 24.7 / 15.0 | 99.8 |
| **720p bilinear (RelWithDebInfo, no LTO; final promoted exe)** | **43.79** | **22.84** | **17.08** | **34.74** | **34.87** | **28.8 / 28.7** | 116.2 |

- **Default choice: 720p internal render, bilinear (FSR 1 off), 1920×1080 borderless, VSync on.** The final promoted RelWithDebInfo exe measured **43.8 FPS mean, 17.08 ms median, 34.7 ms p99, 34.9 ms worst p99, 28.8 FPS average 1% low** (Release+LTO measured 45.3 FPS; the two builds are within run-to-run variance for bilinear and Release/LTO was slightly slower for 720p+FSR1: 38.07 vs 38.53 FPS). It has the best mean/median and typical worst frame while keeping UI text/unit icons legible in the confirmation frame (`logs\bench7\final_720p_bilinear\frames\output_000_1920x1080.png`). **FSR 1+RCAS at 720p is sharper for stills but its extra pass cost ~20% on this Intel Iris Xe** (38.1 vs 45.3 FPS; median 32.3 vs 16.9 ms); 900p+FSR1 gave no gain over native 1080p (34.7 vs 34.6 FPS, still ~33 ms cadence); 540p+FSR1 averaged 39.8 FPS and is visibly softer in its confirmation frame, so 540p was not chosen merely for average FPS. Native 1080p and 900p frames are the sharpest but ~34.5 FPS.
- Build flags compared fairly: Release `-O3 -DNDEBUG` + `VW_LTO=ON` (`upstream\out\gpu-release8\vwport.exe`) vs RelWithDebInfo `-O2 -g`, `VW_LTO=OFF` (`upstream\out\gpu-rwdi8\vwport.exe`) on the same 720p+FSR1 run: 38.07 vs 38.53 FPS mean, 32.32 vs 32.26 ms median, worst p99 117.24 vs 66.78 ms. No speedup from LTO; the final native binary therefore keeps RelWithDebInfo (plus the diagnostic frame-stats change). The pre-session-8 binary is archived as `upstream\out\vwport-pre-session-8.exe` (12,074,496 B, SHA-256 `CF201F0CA3D1A81A0267C21F1F4F55A87FA91CCD882D291BAA0547367ABAE7C6`); final native exe: 12,121,088 B, SHA-256 `B811008E7FE088D7B6352863BC5044B1681303877A9F467CBE499A528A0C4A2C` (RelWithDebInfo, `-O2 -g`, no LTO, no fast-math). EU and CUSA36381 `--check-imports`: exit 0, `Imports: 0 missing`, 160 HLE symbols; `test_build` `build: ok`; `pad-test` PASS (`logs\session8-imports-*.log`, `logs\session8-test-build*.log`, `logs\session8-pad-test.log`). Title/input smoke (15 PNG frames) and 1632×918 save→reload smoke passed on the final binary (`logs\session8-title-smoke.txt`, `logs\session8-reload-smoke.txt`).
- GPU/frame logs: in the final 720p bilinear confirmation, steady battle frames drew ~3,625–3,648 draws/frame, replay 3.8–5.2 ms, GPU wait 2.8–5.0 ms, rings peak 449.6 MiB with 0 overflow in steady state; earlier 720p+FSR1 logged replay ~5.9–6.1 ms / GPU wait ~3.5 ms and 1080p replay ~6.8–7.0 ms / GPU wait ~6.5–7.4 ms. The remaining cost is the ~3,650-draw 2D recorder/GPU work plus vsync cadence; lowering internal resolution removes fill cost but not the draw-submit floor. **Stable 60 FPS was not reached** on this Iris Xe; base is >30 FPS (prerequisite for useful frame generation).

### 20.2 Frame generation: precise blocker (FSR 3.1 rejected)

Official AMD GPUOpen documentation consulted 2026-12-20 (`https://gpuopen.com/fidelityfx-super-resolution-3/`, FSR 3.1.5, part of AMD FidelityFX SDK) states:

- Frame Generation integration requires: **Step 2 — "Replace or create your swap chain using the AMD FidelityFX API DX12 or Vulkan Frame Generation Swapchains"**; **Step 3 — Frame Generation Prepare Dispatch at upscale/TAA time**, with per-pixel motion vectors and depth in supported formats (FSR 3.1 is compatible with third-party upscalers "as long as render-resolution motion vectors and depth, in supported formats, is provided to the API") and camera jitter, plus reactive and transparency+composition masks (the page notes Native AA "still requires reactive, and transparency + composition masks to work correctly!"); **Step 4 — UI handling: "Note: this step is REQUIRED for integration"** (composite UI from another RT, engine callback render of UI on generated frames, or UI-difference pass).
- Minimum frame rate guidance: **"FSR 3 Frame Generation runs best when interpolating from a minimum of 60 fps pre-interpolation (e.g. after upscale)"**, "going below 60 is not recommended", and **"Sub 30fps frame rate pre-interpolation should be absolutely avoided"** due to more prominent interpolation artifacts.
- Supported APIs: DirectX 12 and Vulkan.

This native 2D sprite renderer/presenter does not produce a depth buffer, camera jitter, a per-object motion-vector field, reactive/transparency masks or a separate UI render target, and its SDL/Vulkan presentation path does not implement the FidelityFX frame-generation swapchain / UI-composition integration; base performance is ~34–46 FPS. A correct implementation would require new engine/renderer hooks to capture sprite transforms and UI layers as motion vectors/masks and replace the presentation swapchain — a large new subsystem, not a setting. **No frame generation option is exposed; fake frame duplication/present smoothing is rejected.** FSR 1 spatial upscale + RCAS and lower internal render resolutions remain the supported performance path. The Rust launcher's FSR note carries this rejection wording and the UI continues to list only the two real Europe limits.

### 20.3 Rust launcher and frozen preparation helper

- `launcher-rs\` is a pure-Rust (`std` only, no external crates) launcher: embedded heraldic dark/gold UI (`launcher\web\{index.html,style.css,app.js}`), local 127.0.0.1 HTTP backend with API parity (`/api/status`, `/api/logs`, `/api/validate`, `/api/game-path`, `/api/settings`, `/api/reset-settings`, `/api/launch`, `/api/stop`, `/api/pick-folder`), 17-setting schema/validation/INI persistence, EU CUSA35792 identity validation (param.sfo parser + eboot SHA-256/size/version checks), native/shadPS4 probe selection, relative portable paths, `--state-dir`/`--data-dir`/`RECOMPLAUNCHER_DATA`, `--game`, `--probe`, `--root`, `--port`, `--no-open`, `--serve-seconds`, `--autolaunch` (validate and run headless until the game exits), clear errors. Final launcher binary `UO-EU-Launcher.exe`: 488,960 B, SHA-256 `692221A0F6ECD244C15C1DF68C82475D1785B9CE0AAC858969A8D961D15D3F1D`; frozen runner `uo-runner.exe`: 2,423,063 B, SHA-256 `DD9621D60D7E2F631E1A7CECB5F0CC15DA74BA5C8DB26783B034CE3FB2F5DE7C`.
- **Review hardening applied** (independent reviewer found no Critical; Major/Minor findings were fixed before the final build): Host/loopback + Origin/Referer validation blocking DNS rebinding/CSRF; 64 KB request-body cap and JSON nesting depth limit; cached `/api/status` identity hashing keyed by path + eboot/SFO size/mtime so polling no longer re-hashes the 23 MB eboot every 1.2 s; settings save/reset mutex; Stop reaps first and records the real exit code; absolute `%SystemRoot%\System32\...` paths for PowerShell/taskkill/cmd; pinned PyInstaller `6.22.3`; release license gate exits non-zero on missing notices and `THIRD-PARTY-DLLS.txt` is generated from the DLLs actually copied with hash checks; hidden-file scan (`-Force`) in the cleanup guard. Frozen helper wrapper mirrors upstream `run_role`: strips `--run` and forwards `--after PID` so in-game Apply and restart works; `--script` forwards preparation scripts.
- **Transparency:** the shipped launcher application is pure Rust, but game preparation/launch uses the upstream Python pipeline frozen with PyInstaller (`runner\uo-runner.exe` + `runner\_internal\`, built from our modified `upstream/run.py` + `upstream/scripts`), so **the host needs no Python installation**; the frozen helper embeds its own runtime (Python 3.13.17, PyInstaller 6.22.3). The toolchain as a whole is therefore a Rust launcher + embedded-runtime upstream helper, not pure Rust. A direct fully-Rust launch without reimplementing the ELF preparation/linking pipeline is not straightforward and was not attempted. Pillow is not bundled, so upstream's optional `icon0.png → window_icon.bmp` conversion is skipped (cosmetic; the game window icon falls back to default).
- Tests/evidence: `cargo test` 5 passed / 0 failed (`logs\launcher8-cargo-test.log`); `cargo build --release` exit 0 (`logs\launcher8-cargo-build.log`); frozen runner logs (`logs\runner8-build*.log`); real-Edge UI QA **46 PASS / 0 FAIL**, 13 screenshots (`logs\session8-ui-qa2.txt`, `logs\session8-ui-qa2\`; native launch log shows `Renderer: native (experimental)`, 29 hooks, 160 HLE symbols, 11 PC Options rows, Exit Game, vw.ini loaded, clean Stop); raw security checks PASS (`logs\session8-security.txt`); backend/API + stripped-PATH external package test: `external temp copy of the exact final package with Python and MSYS2/CLANG64 stripped from PATH (`MSYS_PY_IN_PATH=0`) passed: native launch (`Renderer: native (experimental)`, 29 hooks, 160 HLE, 0 errors) + Stop, shadPS4 fallback launch (`Renderer: shadPS4`, 327 HLE, 0 errors) + Stop, invalid/valid folder validation, settings save/invalid-reject/reset persistence, negative `--autolaunch` (exit 1 + clear error) and positive `--autolaunch` (launcher/vwport/runner alive with 0 errors), final `VWPORT=0 RUNNER=0` (`logs\release8-test-final.txt`, `logs\release8-test\`).`.
- Launcher API tests also verified: invalid folder/eboot rejection (clear message), default `render_resolution=720p`/`fsr1=0`/`renderer=native`, settings save/reset persistence in `vw.ini`, invalid renderer rejected with HTTP 400, forbidden Host/Origin rejected with HTTP 403, oversized body rejected/truncated. No stale `vwport`/`uo-runner`/launcher processes at the end of the final run.

### 20.4 RecompLauncher Easy Setup

- Inspected `elripalda/RecompLauncher` README, `docs/DEVELOPERS.md`, `docs/ADD-SUPPORT.md`, `docs/recomplauncher.schema.json`, and examples (`fifawc14.json`, etc.) (GPL-3.0). `recomplauncher.json` at the release root declares: top-level `format: 1`, name; folder input `game` (`formats:[{type:"folder"}]`, `role:"game"`, `check:{file:"eboot.bin", ids:["CUSA35792"]}`); `start.program: ["UO-EU-Launcher.exe"]` with `args: ["--game", "{input:game}", "--state-dir", "{data}", "--autolaunch"]`; INI config `{data}/vw.ini` with `new` defaults (borderless, 720p render, FSR 1 off, RCAS on, Xbox icons, etc.); 17 real settings with choices/sliders; `saves: ["{data}/run/user/savedata"]`; `folders.saves`/`folders.logs`; folder open actions; and `system` requirements (Windows 10, Vulkan 1.3, notes on tested Iris Xe and FG not offered).
- **Schema validation:** `logs\recomplauncher.schema.json` downloaded from `https://recomplauncher.com/schema/recomplauncher.json`; `jsonschema` Draft-7 validation of `recomplauncher.json` in the repo root, staging and package returned **`MANIFEST_ERRORS 0` / `MANIFEST_SCHEMA_VALID`**. `start.program` exists in the package; config/saves paths resolve under `{data}` (matching `--state-dir` / `VW_DATA_DIR=run` and `vw.ini`); `--autolaunch` headless start with the exact manifest arguments was tested with the external temp package and the stripped-PATH environment.
- **Local import vs publishing:** the folder can be added locally as a build/import in RecompLauncher for local testing now (the manifest sits at the package root, and `start` uses the packaged `UO-EU-Launcher.exe` + bundled `runner\`). True one-click distribution still requires an external publishing step not performed here: package the folder as a portable ZIP with `recomplauncher.json` at the archive root (e.g. `UnicornOverlordEU-v0.2.0-Windows-x64.zip`), publish it as a GitHub/hosted release, and list the project on recomplauncher.com. No release URL or hosting claim is invented.

### 20.5 Clean minimal release

- The previous session-7 package was archived outside `dist\` (`.agent\archive\UnicornOverlordEU-portable-session7\`) and the minimal release is built at `dist\UnicornOverlordEU-portable\`: `UO-EU-Launcher.exe`, `Launcher.cmd`, `runner\uo-runner.exe` + `runner\_internal\`, `upstream\out\vwport.exe` + 84 bundled CLANG64 DLLs, `reference\uo-shadps4-edition\out\vwport.exe` + 102 bundled DLLs, `licenses\` (`upstream-GPL-2.0.txt`, `dlls\<msys2-package>\` for every bundled DLL package, `python-runtime\` with Python/PyInstaller/Tcl/Tk/OpenSSL/libffi/zlib/Expat notices), `README.md`, `recomplauncher.json`, `PACKAGE-INFO.txt`, `THIRD-PARTY-DLLS.txt`, `docs\EU_CUSA35792.md`. **Not included:** Python launcher, tests, logs, evidence, caches, staging, user saves, PKG, dump or boot-linked image; the guard rejects such files (`RELEASE_BAD_FILES=0`).
- External temp test of the exact final package with Python and MSYS2/CLANG64 removed from `PATH`: `MSYS_PY_IN_PATH=0`; native launch (`Renderer: native (experimental)`, 29 hooks, 160 HLE symbols, 0 errors) + Stop with vwport/runner cleared; fallback launch (`Renderer: shadPS4`, 327 HLE symbols, 0 errors) + Stop; invalid folder rejected and valid dump accepted; settings saved, bad renderer rejected with HTTP 400, reset restored defaults and persisted in `vw.ini`; negative `--autolaunch` exited 1 with a clear bad-folder message; positive `--autolaunch` kept launcher/vwport/runner alive with 0 error lines; final `VWPORT=0 RUNNER=0` (logs: `logs\release8-test-final.txt` and copied launch logs in `logs\release8-test\`).
- Packaging/check evidence lives in `logs\make-release8*.txt`, `logs\release8-licenses.txt`, `logs\release8-test-final.txt`, `docs\evidence\session8\release\`, with `docs\evidence\session8\` also holding benchmark frames/logs, launcher screenshots and manifest validation output. Raw logs remain under `logs\`. Original EU/CUSA36381 PKGs/dumps/saves were not modified; no commits or publishing were made.

## 21. Update (session 9): built-in PKG installer, native Rust glass launcher and RecompLauncher prepare flow

### 21.1 Objectives
- Add an in-launcher installer that accepts the user's own **Europe CUSA35792 v1.00 base game PKG** and **v1.05 update PKG**, extracts and merges them into the required folder, validates the result and selects it automatically.
- Replace the localhost/browser launcher with a **real native desktop application** (Rust + eframe/egui 0.38.1 + image 0.25.10), using a glass-morphism design, large glowing buttons, and official Unicorn Overlord artwork/logo downloaded from the official ATLUS website, plus OFL fonts.
- Extend the RecompLauncher manifest so Easy Setup asks for the two PKGs, runs a prepare step automatically and then launches the port.

### 21.2 Native launcher rewrite
- `launcher-rs/Cargo.toml` now builds a native eframe/egui application with `image` (PNG/JPEG/WebP decoding). All HTTP server/API/UI code (`/api/status`, Host/Origin checks, local web assets) was removed; `main.rs` only parses CLI flags, handles headless `--prepare-from-pkg` / `--autolaunch`, and starts the native window. Release builds use `windows_subsystem = "windows"` so no console window appears.
- `launcher-rs/src/gui.rs` implements the complete UI: custom-painted translucent glass cards, gradient/glow buttons with hover animations, sidebar navigation, toasts, native file/folder pickers (Windows common dialogs), and six pages:
  - **Play** ? official key art hero, glowing LAUNCH GAME / STOP buttons, identity and metadata, path input with Browse/Validate/Use, renderer + resolution quick chips, FSR 1 / RCAS toggles, official gallery strip and runtime status.
  - **Extract PKGs** ? base/update PKG cards, output folder, EXTRACT & MERGE PKGs / CANCEL buttons, animated progress, status, live Orbis log, open-log-folder and Go to Play.
  - **Settings** ? all 17 real settings in Display/Upscaling/Controls/Advanced glass groups with LIVE/RESTART tags, segmented chips, gold sliders, animated toggles, Save / Reset.
  - **Controls** ? keyboard/mouse and Xbox/DualShock 4 mappings plus mouse-behaviour notes.
  - **Logs** ? live newest-run log with refresh/copy/open-folder.
  - **About & Credits** ? official character renders, project summary, credits and legal disclaimer.
- `main.rs`/`gui.rs` support `--page play|setup|settings|controls|logs|about`, `--scroll <points>`, `--window-size WxH` and `--screenshot <path>` for deterministic captures of the real native window. Screenshots from the native app were checked visually (Play, Setup, Settings, Controls, About); button labels were re-centered after review.
- Embedded assets live in `launcher-rs/assets/` and are compiled into the executable: official `logo.png`, `og_img.jpg` (hero), `features/ss_01..03.jpg` (world/story/battle), composited character renders (angels/elven/humans/bestrals), a processed ambient background and app icon, plus Barlow (4 static faces) and Cinzel Decorative (2 faces) fonts with their SIL OFL 1.1 texts. Source URLs and processing are listed in `launcher-rs/assets/SOURCES.md`.

### 21.3 Built-in PKG extraction and merge
- Bundled Orbis CLI v0.6.0 (`third_party/orbis/orbis.exe`, SHA-256 `41fc9fda5a48e472d676c7a07489bdfc1bdeec5758ff400822d80288480a2e90`, MIT OR Apache-2.0; release path `tools/orbis/orbis.exe`).
- New `launcher-rs/src/extract.rs` backend: PKG magic/header validation, base?update check, output folder validation (must not exist or be empty; rejects drive roots, non-empty folders and stale rollback folders), Orbis locator, streamed stdout/stderr logging (last 80 lines shown), phase messages, cancel via atomic flag + `taskkill /T /F`, partial-output and `.<name>.orbis-install` cleanup on failure/cancel, base SFO identity check (CUSA35792 / expected CONTENT_ID / APP_VER 01.00 after extraction), `orbis install --merge`, final `App::validate_game` check against the exact Europe v01.05 eboot hash, and automatic `set_game_dir` selection.
- Orbis exit code 3 during base extraction (optional `sce_sys/license.info` skipped) is accepted; update merge requires exit 0; any failure reports the phase/log and removes the partial dump.
- New standalone script `scripts/prepare-game.ps1` (wrapped by `Prepare-Game.cmd`): prompts for base PKG, update PKG and output folder (or accepts `-BasePkg`, `-UpdatePkg`, `-OutputDir`, `-CheckOnly`, `-Help`), locates the bundled Orbis in `third_party\orbis` (repo) or `tools\orbis` (release), checks PKG headers and disk space (~9 GB), runs extract + merge, verifies the merged eboot SHA-256 and writes `launcher\data\state.json` for the default launcher state.
- CLI integration: `--prepare-from-pkg --base-pkg=... --update-pkg=... [--output-dir=...] [--state-dir=...]` prints RecompLauncher-style `progress <0-1> <text>` lines, writes the dump to `<state>/game/CUSA35792-base` by default and exits 0; a repeat run prints `progress 1 Already built` and exits 0 after verifying the existing dump. Inputs can use `--flag=value` or `--flag value`; base/update errors print `wrong-input game <reason>` / `wrong-input update <reason>` as the last line.
- Launcher interactive state polls the extraction handle, shows phase + live log + animated progress, disables Launch during extraction, handles succeeded/failed/cancelled transitions with toasts, and reloads identity/state after success.

### 21.4 RecompLauncher manifest
- `recomplauncher.json` now declares file inputs `game` (Europe base v1.00 `.pkg`) and `update` (matching v1.05 `.pkg`), a `prepare` step (`UO-EU-Launcher.exe --prepare-from-pkg --base-pkg={input:game} --update-pkg={input:update} --state-dir={data}`), `prepare.done` files under `{data}/game/CUSA35792-base` (eboot, Unicorn.CPK, UnicornPatch.CPK, sce_sys/param.sfo), and `start` (`UO-EU-Launcher.exe --game={data}/game/CUSA35792-base --state-dir={data} --autolaunch`). Settings/config, saves and actions are unchanged.
- Validated against the official Draft-07 schema (`MANIFEST_ERRORS 0`, `MANIFEST_SCHEMA_VALID`). Official RecompLauncher badge added to README (links to https://recomplauncher.com until the project is listed).

### 21.5 Verification
- `cargo test` (launcher-rs): **9/9 passed** (settings/SFO/JSON/SHA-256, extract preflight valid/invalid cases, output suggestion, cancel/slot exclusivity). `cargo build --release` exit 0.
- Release binary: **8,343,552 bytes**, SHA-256 `38062c1ccf24fc3b9a46022a6da38ec6294b159d1e7bdb7ecdd7d9cce140f411`; native UI release screenshot and RecompLauncher-style idempotent prepare (`progress 1 Already built`, exit 0) verified.
- End-to-end CLI extraction with real base/update PKGs: exit 0, progress lines `0.02 ? 0.05 ? 0.78 ? 0.96 ? 1`, output 53 files / **7,396,616,846 bytes**, `eboot.bin` SHA-256 `ddb096891afa19a92f58b4ce4acb63cda7e6b7c71390a24ef214bb4cfbe2d02f`, `state.json` updated; second run `progress 1 Already built`, exit 0. RecompLauncher-style default output `<state>/game/CUSA35792-base` tested the same way.
- Wrong-input tests: bad PKG header -> HTTP/CLI preflight error; identical base/update -> refused; non-empty output -> refused; Orbis failure on fake PKGs -> state failed, partial output removed.
- Automatic prepare path with `--base-pkg/--update-pkg` and state default validated through the RecompLauncher argument form; headless `--game <dump> --state-dir ... --autolaunch` launched the packaged/workspace native runtime (`Renderer: native (experimental)`, 160 HLE symbols, 11 PC Options rows, 1728 shaders, 29 graphics hooks).
- Standalone script: `-Help`, `-CheckOnly` with real PKGs, bad header and non-empty output cases checked; portable-package run details in 21.6.
- Clean release: 1,593 files, 325,843,135 bytes (~310.75 MB), forbidden game-data/test/cache/log files: 0; Orbis binary+licenses, Prepare-Game script, Rust dependency notices/licenses, OFL fonts and ART-SOURCES included.

### 21.6 Portable package verification
- Exact package copied to an external temp folder with `PATH` reduced to `C:\Windows\System32;C:\Windows;C:\Windows\System32\WindowsPowerShell\v1.0` (no Python, no MSYS2): standalone `prepare-game.ps1` extracted+merged with the bundled `tools\orbis\orbis.exe` into the validated dump (53 files, 7,396,616,846 bytes, eboot SHA-256 `ddb09689?be2d02f`) and wrote launcher state; package launcher idempotent prepare printed `progress 1 Already built` (exit 0); native window `--screenshot` capture succeeded (1,723,921 bytes); headless `--autolaunch` launched the packaged native runtime (`Renderer: native (experimental)`, `upstream\out\vwport.exe`) and the fixed shadPS4 fallback (`Renderer: shadPS4`, `reference\uo-shadps4-edition\out\vwport.exe`); both stopped cleanly with 0 leftover vwport/runner processes. The final rebuilt package binary (`38062c1c?140f411`) was re-checked in an external copy for idempotent prepare (`progress 1 Already built`) and native GUI screenshot. Raw logs: `logs/portable9-test.txt`.

### 21.7 Caveats
- Official artwork/logo/character renders are ? ATLUS / SEGA and downloaded from the official site; they are used only for the launcher/README presentation and are not GPL-licensed.
- `launcher-rs` assets are embedded in the exe; rebuilding requires Cargo (internet access on first build for crates.io dependencies). The frozen runner still embeds Python for the upstream preparation pipeline.
- PKG extraction requires original/complete Europe packages, about 9 GB free disk; only the verified CUSA35792 v1.05 output is accepted.
- Menu mouse remains pointer-directed D-pad pulses; battle map glove cursor is direct. Physical controllers, audible audio, 60 FPS in battle and FSR 3.1 frame generation caveats from earlier sections remain unchanged.

## 22. Update (session 10): start-menu mouse on a virtual left stick, in-game keyboard icon bar, launcher icon and workspace cleanup

### 22.1 Start/title and menu mouse: virtual left stick + pointer capture
- **What the user reported:** the in-game battle-map camera/glove cursor already moved perfectly; mouse navigation on the **start/title menu** did not move through the list the way holding a left thumbstick would. Probing the title at 1632x918 showed the old implementation turned relative mouse motion into one-sample D-pad pulses with an at-most-two-step queue and an 80 ms cooldown: a 100-point flick moved only one title item, while a virtual stick held for 500 ms moved three items (New Game -> System).
- **Virtual left stick (`upstream/src/runtime_pad.c`):** menu mouse travel now accumulates in residual points; every `menu_mouse_threshold` points (default **24** points at a 918-high reference, clamp 4-80) adds a signed hold of `menu_mouse_repeat_ms` (default **150 ms**, clamp 20-500) along that axis. While the hold lasts, every pad sample carries `left_x`/`left_y` at 255/0 exactly like a held stick, so the game performs its own menu repeat and a longer mouse movement travels through the list. Equal reverse travel cancels the hold and returns to the same item; a hold is capped at 12 steps per axis; physical stick/WASD/injected-stick/D-pad input takes priority and clears the virtual hold. Wheel notches remain one-sample D-pad pulses with their own 70 ms cooldown.
- **Pointer capture (`upstream/gpu/platform/window.cpp`, `sdl_window.h`):** while the game window is focused and the overlay is not capturing input, the pointer switches to SDL relative mouse mode. Menu movement and the battle-map glove cursor are therefore unbounded (no stopping at a desktop/window edge), and the system pointer is hidden. Losing focus or opening the overlay releases the pointer. `VW_MOUSE_CAPTURE=0` restores the old hide-only, edge-limited behavior. The capture recentre warp is not player input: `runtime_pad_suppress_mouse_motion(180)` plus the focus-gain drain in `runtime_pad.c` ignore relative motion for 180 ms after capture/focus changes so the title selection and glove cursor never jump. A 1 px real mouse nudge switched the active device to keyboard without moving an item.
- **Verified on the real title window (1632x918, focused, desktop captures):** baseline New Game + keyboard icon bar; a 100-point flick moved selection **New Game -> Load Game -> Library -> System -> Exit Game** (four stick steps, observed during the 600 ms hold, stable afterwards), matching the hold duration rather than a single pulse. Focus helper min/restore and the title boot sequence produced no phantom selection jump after the suppression fix. In-game mouse capture behavior is unchanged apart from the suppression guard; the user confirmed camera movement in game already works as desired.
- **Tunables (env or `vw.ini`):** `menu_mouse_threshold` / `VW_MENU_MOUSE_THRESHOLD` (24), `menu_mouse_repeat_ms` / `VW_MENU_REPEAT_MS` (150), `menu_wheel_repeat_ms` / `VW_MENU_WHEEL_REPEAT_MS` (70). New `keyboard_hud=1` / `VW_KEYBOARD_HUD=0` controls the in-game keycap bar.

### 22.2 Keyboard buttons with icons in game
- **Keycap rendering (`upstream/gpu/platform/vw_overlay.cpp`):** added a custom-drawn glass-and-gold keycap widget (dark face, bronze side, gold rim, top gloss, centred text) with arrow icons and mouse-body icons (left/right button highlighted). Existing key names from `runtime_pad_describe(1, i)` are formatted as compact caps (`SPACE`, `SHIFT`, `ENTER`, `TAB`, `BKSP`, `ESC`, `W/A/S/D`, ...), so remapped keys are respected automatically.
- **In-game keyboard icon bar (`KeyboardHud`, F2 toggles, default on):** shown while keyboard/mouse is the last active input device and no overlay menu/text/save-list/F1 legend is open. Menu layout: `[W][A][S][D] Navigate`, `[Space] Confirm`, `[Left Shift] Back`, `[Enter] Options`, `[Tab] Touchpad`, `[F1] Keys` (using the current bindings). Battle-map layout: mouse icon `Cursor`, left-button icon `Select`, right-button icon `Back`, arrow icons `Camera`, options key `Options`, `F1 Keys`. The bar hides automatically when a controller is the last active device and returns after keyboard/mouse input. It is not drawn in frame dumps (overlay-presented frames only); verified via desktop captures and F1/F2 real OS key input, including `Runtime: keyboard icon bar: off/on` log lines.
- **F1 legend rebuilt with keycap icons:** actions and keycap rows (Cross confirm, Circle back, Square, Triangle, L1/R1, L2/R2, L3/R3, Options, Touchpad with Tab/Backspace, D-pad, Left stick WASD, Right stick arrows), plus mouse/capture and F2 notes. KeyHint fallback text updated for when the bar is off.
- **Honest scope:** the game's own controller prompts still use its PlayStation/Xbox/Nintendo sprite sets (selected via `button_icons`); keyboard/mouse play shows the game's Xbox-letter fallback prompts plus this overlay keycap bar and F1 keycap legend, because the game has no keyboard glyph sprite set and no keyboard sprites were injected into `Interface_Button.mbs`. The shadPS4 fallback runtime binary is unchanged; these input/HUD improvements are in the default native EU runtime.
- Launcher 0.3.1 adds `keyboard_hud` (bool, default 1, live) to Settings > Controls (18 runtime settings total) and updates the Controls page text; `cargo test` 9/9 passes.

### 22.3 Launcher icon + Windows executable resources
- **Original icon:** `launcher-rs/assets/icon/launcher_icon.svg` (generated by `assets/icon/make_icon.py`, rasterized by headless Edge, masked with Pillow) is a glass-and-gold "Unicorn Crown" badge: gold five-point crown with jewels, spiral silver horn inside a gold ring, frosted navy glass tile with cyan/violet/crimson aurora, stars and a small crimson ribbon. `launcher_icon.png` is 1024x1024; `launcher.ico` holds 16, 20, 24, 32, 40, 48, 64, 128 and 256 px frames. No official ATLUS/SEGA artwork is used in the icon.
- **Embedded into the EXE:** `launcher-rs/assets/icon/launcher.rc` (ICON + VERSIONINFO with FileDescription "Unicorn Overlord Europe Launcher", ProductName "Unicorn Overlord Europe PC Launcher", version 0.3.1) is compiled by `launcher-rs/build.rs` with the Windows SDK `rc.exe` (no new Cargo crates; no `windows.h` include required; `RC=...` override). Verified `ExtractAssociatedIcon` returns the icon and `FileVersionInfo` shows 0.3.1 metadata. The window icon (`assets/img/icon.png`) is now a 256 px copy of the generated icon.
- **Build:** `cargo test` 9/9, `cargo build --release` exit 0; final launcher `UO-EU-Launcher.exe` **8,516,608 bytes**, SHA-256 `40a1abba5a83493477123442857e7443817308f7abec0d66add0ec39e57d6784`. Release GUI screenshots for Play, Settings (shows Keyboard icon bar toggle) and Controls were captured and visually checked.
- **Final native EU runtime:** `upstream/out/vwport.exe` **12,173,824 bytes**, SHA-256 `c448a80490b3cb07e913ba2c6e4a58bb86d84416ad19f28c1358ba1b31838a23`; `tests/test_pad.c` compiled with `-Werror` and passed, including virtual left-stick menu hold/cancel/decay, wheel, button icons and keyboard icon bar toggling. Fixed shadPS4 fallback remains **8,210,944 bytes**, SHA-256 `ab8b5b510bff013e2a4fa86a65549426bf125d994bd336133e379fb9918314f7`.
- Launcher release assets embedded in the package are unchanged official art/fonts plus the new icon in the launcher binary; sources/credits are updated in `launcher-rs/assets/SOURCES.md` and release `licenses\launcher-rust\ART-SOURCES.md`.

### 22.4 Workspace cleanup (saves preserved)
- Removed obsolete development material that is no longer needed to build, launch or document the Europe port: reference CUSA36381 dumps/PKGs and their Orbis install staging, the Dragon's Crown Pro reference clone, the old `re-cusa36381` RE workspace, legacy shadPS4 build trees/rollback executables (keeping `reference\uo-shadps4-edition\out\vwport.exe` for the fallback), `tools\prebuilt`, old log/probe/frame directories, large `docs\evidence` captures, `.agent` archives/scratch, old `upstream\out` build caches/extra test binaries (keeping `vwport.exe`), unused root dev `user-*` state, and `launcher-rs\target` after the final release build. `launcher\data` (the launcher's actual settings, logs, saves and save backups) is left untouched; `run-eu\user` save state is preserved. The cleanup script did not touch the user's own original Europe packages or saves; `dump\CUSA35792-base` remains in the workspace.
- Save-safety check: SHA-256 hashes of all files under `launcher\data\run\user\savedata\` (GLOBALDATA, SAVEDATA0 and SAVEDATA1 plus metadata/icon files) were recorded before cleanup and verified identical afterwards; `SAVEDATA1\UCSAVEFILE.DATA` is 5,109,536 bytes.

### 22.5 Caveats
- Keyboard icon bar is an overlay and the F1 legend is keycap-based; game-rendered controller prompts are unchanged controller sprites. Battle-map keycap layout compiles and shares the verified keycap drawing path, but only the title/menu layout and F1 legend were visually captured in this session.
- Physical Xbox/DualShock 4 hardware and audible audio quality remain unverified; a connected resting Xbox controller is detected by SDL (initial active device may be Xbox until keyboard/mouse input), which is expected.
- 60 FPS in battle on Iris Xe and FSR 3.1 Frame Generation limitations from sections 19-20 are unchanged. The optional shadPS4 fallback binary was not rebuilt in this session.

