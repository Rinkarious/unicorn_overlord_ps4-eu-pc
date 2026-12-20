# Launcher asset sources

The images below are embedded in `launcher-rs` (`include_bytes!`) and are used solely to present this
unofficial fan port. Unicorn Overlord artwork, character designs, logo and screenshots are
© ATLUS / © SEGA and are **not** covered by this project's GPL license. No game executable or game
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
| `img/icon.png` | `logo.png` | crest cropped, scaled and placed on a rounded dark badge |

## Fonts (SIL Open Font License 1.1)

Downloaded from the Google Fonts repository (`https://github.com/google/fonts`):

| Embedded file | Source | License |
| --- | --- | --- |
| `fonts/CinzelDecorative-Bold.ttf`, `fonts/CinzelDecorative-Regular.ttf` | `ofl/cinzeldecorative/` | SIL OFL 1.1 — `fonts/OFL-CinzelDecorative.txt` |
| `fonts/Barlow-Regular.ttf`, `Barlow-Medium.ttf`, `Barlow-SemiBold.ttf`, `Barlow-Bold.ttf` | `ofl/barlow/` | SIL OFL 1.1 — `fonts/OFL-Barlow.txt` |

## Launcher libraries

- **eframe / egui** 0.38.1 — MIT OR Apache-2.0
- **image** 0.25.10 — MIT OR Apache-2.0

See `licenses/launcher-rust/` in the portable release for the dependency inventory and notices.
