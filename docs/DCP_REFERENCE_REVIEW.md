# Reference review: `saulob/dragons-crown-pro-pc` — route classification and what transfers to Unicorn Overlord EU (CUSA35792)

Reviewed clone: `reference/dragons-crown-pro-pc`, HEAD `f0fd8818e585` ("Release 2.1.0", 2026-12-17), 1875 files,
no submodules, GPL-2.0-or-later. Everything below cites the source tree, not the README.

## 1. Classification (first deliverable)

**Dragon's Crown Pro PC is NOT a static recompilation (no AOT translation of the game's executable into C/C++).**
It is the same family as the Unicorn Overlord **`shadps4-edition`** branch:

* **CPU:** the game's original PS4 x86-64 executable runs directly on the PC's x86-64 CPU. On Android only, the
  same x86-64 code is translated to ARM64 at run time by FEXCore.
* **PS4 libraries:** replaced by the port's own runtime (`src/runtime_*.c`), imports resolved by name at load.
* **GPU:** a **vendored shadPS4 video core** — PM4 command processing, GnmDriver/VideoOut, a GCN→SPIR-V **shader**
  "recompiler" and the Vulkan renderer. The "recompiler" here translates GPU shaders at run time, not game code.
* **Hybrid only in the CPU sense on non-x86 hosts (Android/FEX), never on PC.**

### Evidence (file:line)

| What | Where | Evidence |
| --- | --- | --- |
| Boot image = copied segments, not generated code | `scripts/prepare_image.py:1,22,55-69,97` | docstring "Build the loader's boot image (DCPBOOT1) from a prepared game tree"; `MAGIC = b'DCPBOOT1'`; `map_eboot` copies `span(elf, p['offset'], p['filesz'])` into `image[p['vaddr']:…]`; `link_modules` links bundled `.prx` modules after it |
| Loader enters the original code | `src/loader.c:1101-1118,1536-1547` | reads `boot_tables`, maps image, applies relocations; `printf("Entering original x86-64 code at guest offset 0x%…")`; `((Entry)(image + entry))(&params, guest_exit)` — direct call into the guest image |
| CPU backend = native x86-64 on PC | `src/guest_cpu.h:5-6,26`; `src/guest_cpu_native.c:2,18-19` | "x86-64 hosts run guest code natively (guest_cpu_native.c); ARM64 hosts run it on FEXCore (guest_cpu_fex.cpp)"; `guest_cpu_backend_name()` returns `"native x86-64"` |
| FEX is Android-only | `android/native/CMakeLists.txt:289,306,309`; root `CMakeLists.txt:132` | FEX source added only to `dcp_android`; the PC executable compiles `src/guest_cpu_native.c` |
| GPU = shadPS4 video core | `gpu/CMakeLists.txt:1-2,43-44,54-61` | "Video core: shadPS4's Liverpool/Vulkan renderer, shader recompiler, GnmDriver, VideoOut and kernel event queues, joined to the C loader through shim/dcpgpu.cpp."; globs `shadps4/video_core/*.cpp` and `shadps4/shader_recompiler/*.cpp` into `add_library(dcpgpu STATIC …)` together with `core/libraries/gnmdriver/gnmdriver.cpp`, `videoout/driver.cpp`, `videoout/video_out.cpp`, `kernel/equeue.cpp` |
| Vendor pin | `gpu/VENDOR.txt:1-2` | "Vendored from https://github.com/shadps4-emu/shadPS4 commit b4e7ae776071… Directories: src/video_core, src/shader_recompiler, src/common, src/core/libraries/{gnmdriver,videoout}, …" |
| Runtime ↔ GPU interface | `src/dcpgpu.h:1,32,42` | "Interface between the loader/runtime and the video core (shadPS4-derived, gpu/shim/dcpgpu.cpp)."; `dcpgpu_init` "Creates window, renderer and GPU command processor"; `dcpgpu_resolve` "Function for an imported NID ("NID#lib")" |
| Final executable composition | root `CMakeLists.txt:183-208` | `DCP_MAIN_SOURCES` = `loader.c`, `boot_tables.c`, hook files, `runtime_*.c`, platform files; links `dcp_launcher`, `dcpgpu`, SDL3, FreeType. No generated game code |
| No game-code recompiler anywhere | tree scan (`logs/dc-ref-tree.txt`) | every path containing "recomp" is under `gpu/shadps4/shader_recompiler/…` (GPU shader IR → SPIR-V/GLSL) except the RecompLauncher packaging manifests `recomplauncher.json`/`.recomp.json`; `tools/` has only build/test/package scripts |
| Only a runtime shader translator exists | `gpu/shadps4/shader_recompiler/backend/spirv/emit_spirv*.cpp`, `…/backend/glsl/emit_glsl.cpp`, `gpu/shadps4/video_core/amdgpu/{liverpool.cpp,pm4_cmds.h}` | GCN shader frontend/IR + SPIR-V/GLSL emitters; PM4 command decoder/renderer = shadPS4's video core |

**Shared lineage with our port:** the Unicorn Overlord `shadps4-edition` branch's `gpu/VENDOR.txt` names the *same*
shadPS4 commit `b4e7ae7` and the *same* list of backported recompiler correctness fixes, with only the local-change
prefix differing (`vw:` vs `dcp:`). DCP's video core and UO's shadPS4-edition video core are effectively the same
shadPS4-derived base.

**Comparisons that follow from this:**

| Route | Game code | GPU | Is it static recompilation? |
| --- | --- | --- | --- |
| Dragon's Crown Pro PC | original x86-64, native | shadPS4 video core (PM4 + shader recompiler + Vulkan), vendored `b4e7ae7` | No |
| UO `shadps4-edition` (our EU baseline, prebuilt `shad4\vwport.exe`) | original x86-64, native | shadPS4 video core, vendored `b4e7ae7` | No |
| UO `main` v1.8.0 "native renderer" | original x86-64, native | port's own Vulkan renderer that hooks the game's statically-linked Gnmx functions at v01.04 offsets | No (and CUSA36381-only) |
| AOT static recompilation | lifted to C/C++ at build time | any | Yes — not what any of these ports do |

## 2. How DCP supports 8 builds across 4 regions (the transferable engineering)

* **Per-build profile table** — `scripts/game_profiles.py`: each `TITLE_ID` has `versions` with ordered layers
  (`{'app_ver', 'sfo_version', 'update'}`), `eboot_sha256`, `eboot_canonical_sha256` (canonical fingerprint, so a
  differently-wrapped decrypted ELF is recognised), `folder`, `regional_archive`, `modules` to link, and
  `core_patterns` to extract. `launcher/game_profile.cpp` mirrors it for the C++ launcher and
  `tests/launcher_tests.cpp` checks both agree.
* **Structural site locators for non-reference builds** — `launcher/build_scan.h:86-109,111-163`,
  `launcher/build_scan_sites.cpp:1-60`, `launcher/feature_sites.cpp`:
  * `SiteSpec { feature, name, kind (Function/Hook/Call/Jump/Load/Window), pattern (hex with "??" for displacements
    that move with the build), anchor, expected, reference[5] }`; `RelationSpec` (`kCallsSite`: every match of
    `from` is a call/jump to the `to` site; `kSameTarget`).
  * `ScanResult` statuses `kUnique / kGroup / kMissing / kAmbiguous`; a feature resolves only when every site is
    found the expected number of times, relations hold and nothing overlaps; otherwise it is refused and the first
    failing site is named (`src/feature_sites.h:1-6`). `SolidFingerprint` is FNV-1a over the pattern's solid bytes.
  * The pattern table (`build_scan_sites.cpp`) holds the reference-build addresses for five builds; the table is
    read-only and never makes a build supported by itself (`build_scan.h:2-3`).
* **Contract/parity tests without game files** — `tests/parity/build_contract.h/.cpp` (one contract row per
  build: capability, mapping path `kStatic/kSignature/kShared/kNotNeeded`, parity between base and update),
  `tests/feature_sites_tests.cpp`, `tests/parity/scan_fixture.cpp` (synthetic executables). `tools/test.ps1 -Full`
  is the parity gate and prints per-build `PASS real` / `PASS synthetic`.
* **Boundary for Unicorn Overlord:** the *mechanism* (profile table + masked-signature locators + relations +
  expected counts + contract tests + explicit refusal) is generic and license-compatible; the *patterns* are
  Dragon's Crown Pro's own code bytes and are useless for Unicorn Overlord. Nothing from DCP's tables may be reused
  for UO, and UO's own v01.04 signature material would first have to be shown distinctive enough for the EU eboot.

## 3. Other areas inspected

| Area | DCP findings (source) | Relevance to UO EU |
| --- | --- | --- |
| Launcher / installer | TRG Launcher 1.1.0 (MIT) pinned in `gpu/deps.txt:9`, built as static libs (`launcher/CMakeLists.txt:1-23`); `dcp_launcher_core` (`launcher/CMakeLists.txt:36-50`) holds PKG extraction (`launcher/pkg_extract.cpp`, `scripts/pkg_extract.py:1-15`, FPKG only, derived from shadPS4's old `PKG::Extract`), game install, build scan, profiles, headless CLI; `recomplauncher.json` + `.recomp.json` manifests for the RecompLauncher front end | The UO launcher (`launcher/vw_launcher.py`) is Tk + in-game ImGui and knows only CUSA36381; DCP shows the value of a per-build identity table and folder/PKG install verified before unpacking. Not adopted this round (a launcher change is UI work gated on the runtime path) |
| Input | `src/runtime_pad.c:1-4` "libScePad on up to four SDL3 gamepads (pad handle N is player N); the keyboard plays the player Keyboard Player names…"; per-device spawn/logging, keyboard-player slot, controller assignments, bindings in `dcp_keys.c`/`dcp.ini`, rumble | UO already uses SDL3 gamepads + keyboard/mouse + `VW_PAD_FILE` scripted input; DCP's 4-pad assignment is a possible later enhancement, not needed for the EU baseline |
| Upscaling | `docs/GRAPHICS.md:135-141`: per frame SMAA 1x → **FSR 1** (window larger than picture) → **RCAS**; `docs/GRAPHICS.md:364-368` and `gpu/VENDOR.txt:4-6`: the inherited temporal upscaler (FSR 3.1, FSR 4, DLSS, TAA) with God of War III's camera/object motion vectors "was removed"; DCP never ran them | Corroborates our finding: **DCP does not integrate FSR 3.1**; the sibling port keeps spatial FSR 1 + RCAS (+ SMAA) for its 2D/3D frame content. UO `main` also ships FSR 1 + RCAS (+ Anime4K). No FSR 3.1 work is warranted on the EU shadPS4 path |
| Shaders / cache | shadPS4 `shader_recompiler` + `video_core` from `b4e7ae7`, with recompiler correctness fixes backported after that commit (`gpu/VENDOR.txt:8-12`) | Same vendor base as UO `shadps4-edition`; UO's EU run already produces `run-eu/user/cache/CUSA35792/*.spv` (134 files). DCP's extra backports are candidates only if a shader problem appears |
| Performance | Same shadPS4-derived video core class (PM4 decode + shader recompilation + Vulkan); DCP adds its own frame-preparation/recording tuning in `gpu/shim` and `gpu/shadps4` | No drop-in performance code for UO; UO's own `VW_FRAME_STATS` numbers on the EU baseline are the measure to use |

## 4. License and reuse constraints

* DCP original code: **GPL-2.0-or-later** (`LICENSE`); vendored shadPS4 files GPL-2.0-or-later
  (`packaging/licenses/THIRD-PARTY-LICENSES.txt:13-15`); TRG Launcher MIT (`:64`); Dear ImGui MIT (`:48`); SDL3 Zlib
  (`:94`); FidelityFX FSR 1 (`:28`). Fonts (Noto, DejaVu), icons, localizations and community assets have their own
  terms (`README.md` Credits; `packaging/licenses/THIRD-PARTY-LICENSES.txt`).
* UO port: GPL-2.0-or-later. Code-level reuse of DCP's GPL-2.0-or-later code would be license-compatible with
  notices kept, and MIT TRG Launcher is compatible too; **no DCP code, tables, localization or assets were copied
  into the UO tree this session** — only the architectural findings above. DCP's signature/layout tables are
  game-specific and must not be reused for Unicorn Overlord.

## 5. Conclusion for routing Unicorn Overlord EU (CUSA35792)

1. The reference's actual build route is the **shadPS4-derived video core + native x86-64 CPU execution** — the
   same architecture as UO's `shadps4-edition` binary, which is exactly the binary that already boots and renders
   the EU dump (`logs/eu-launch-shadps4.stdout.txt`, `logs/display_000_1920x1080_conv.png`).
2. Therefore the EU-only route aligned with the reference is: **stay on the UO shadPS4-edition baseline for
   CUSA35792** (no native-renderer address RE, no CUSA36381 reference dump needed), and adopt DCP's *discipline*:
   explicit per-build identity for CUSA35792, per-build capability gating, and contract tests that do not need game
   files.
3. Optionally, if a CUSA36381 dump ever becomes available, DCP's masked-signature locator technique is the model
   for locating UO's Gnmx/feature sites in other builds — with UO's own byte patterns, none of DCP's.
