# Launcher asset sources

The images below are embedded in `launcher-rs` (`include_bytes!`) and are used solely to present this
unofficial fan port. Unicorn Overlord artwork, character designs, logo and screenshots are
Â© ATLUS / Â© SEGA and are **not** covered by this project's GPL license. No game executable or game
data is included.

## Official Unicorn Overlord media

Downloaded from the official ATLUS site `https://unicornoverlord.atlus.com/` on 2026-12-20:

| Embedded file | Source URL | Processing |
| --- | --- | --- |
| `img/logo.png` | `https://unicornoverlord.atlus.com/media/img/logo.png` | none |
| `img/hero_castle.jpg` | `https://unicornoverlord.atlus.com/media/img/og_img.jpg` | none |
| `img/story.jpg` | `https://unicornoverlord.atlus.com/media/img/features/ss_02.jpg` | none |
| `img/world.jpg` | `https://unicornoverlord.atlus.com/media/img/features/ss_01.jpg` | none |
| `img/battle.jpg` | `https://unicornoverlord.atlus.com/media/img/features/ss_03.jpg` | none |
| `img/characters.png` | `character/angels.webp`, `character/elven.webp`, `character/humans.webp`, `character/bestrals.webp` | composited side by side on transparency |
| `img/bg_ambient.jpg` | `features/ss_01.jpg` | blurred, color-graded and darkened for the glass UI backdrop |
| `img/icon.png` | original (`assets/icon/launcher_icon.png`, 256 px copy) | generated glass-and-gold "Unicorn Crown" launcher badge for the window icon |

## Launcher icon (original artwork)

`assets/icon/launcher_icon.svg`, `launcher_icon.png` (1024x1024) and `launcher.ico` (16-256 px
multi-resolution Windows icon) are an original emblem drawn for this fan launcher: a stylised
gold crown with a spiral unicorn horn inside a gold ring on a frosted navy glass tile, with
stars and a small crimson ribbon. No official ATLUS/SEGA artwork is used in the icon. The SVG is
rendered to PNG with headless Microsoft Edge and masked to a rounded square with Pillow
(`assets/icon/make_icon.py`; the SVG is the master source). The
`.ico` is compiled into `UO-EU-Launcher.exe` by `build.rs` via `assets/icon/launcher.rc`, and
the PNG is embedded for the egui window icon.

## Fonts (SIL Open Font License 1.1)

Downloaded from the Google Fonts repository (`https://github.com/google/fonts`):

| Embedded file | Source | License |
| --- | --- | --- |
| `fonts/CinzelDecorative-Bold.ttf`, `fonts/CinzelDecorative-Regular.ttf` | `ofl/cinzeldecorative/` | SIL OFL 1.1 â€” `fonts/OFL-CinzelDecorative.txt` |
| `fonts/Barlow-Regular.ttf`, `Barlow-Medium.ttf`, `Barlow-SemiBold.ttf`, `Barlow-Bold.ttf` | `ofl/barlow/` | SIL OFL 1.1 â€” `fonts/OFL-Barlow.txt` |

## Launcher libraries

- **eframe / egui** 0.38.1 â€” MIT OR Apache-2.0
- **image** 0.25.10 â€” MIT OR Apache-2.0

See `licenses/launcher-rust/` in the portable release for the dependency inventory and notices.

