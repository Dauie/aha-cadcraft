# Aha Datum channel icons

The Aha artwork is original work by Aha Studio contributors, MIT OR Apache-2.0.
See `NOTICE`, `ATTRIBUTION.md` and `nightly-provenance.json`. Trademark rights are reserved.
The historical source paths are not installation names. Install only the matching
`com.ahaos.studio.datum` or `com.ahaos.studio.datum.nightly` icon and executable from the same edition.

The stable inputs are the approved RGBA exports, including the native 1024 square.
Windows uses nine PNG frames including 20 and 40. Apple uses eleven ICNS slots
from an 824 square centered at (100, 100) within a transparent 1024 square.
Nightly multiplies final RGB by 0.8, rounding to the nearest integer, without changing alpha.
The channel-specific 256 theme icons are in `hicolor/256x256/apps`.

For a read-only comparison use `python3 -IB packaging/aha_icons.py` from the repository
root with Pillow 12.1.1. Do not run historical regeneration instructions on these assets.

## Historical artwork notes (upstream revisions only)

# App icons

The stable icon is `cadcraft-1024.png` (the padded master). The packaging scripts derive the other
sizes from it:

| File | Where it goes |
|---|---|
| `cadcraft.ico` | `cadcraft.exe` resources and the MSI shortcuts (Windows) |
| `cadcraft.icns` | `CADCraft.app/Contents/Resources` (macOS) |
| `cadcraft-256.png` | the window and About icon on Linux, and the AppImage/menu entry |
| `hicolor/<size>/apps/ai.storyteller.cadcraft.png` | the freedesktop icon theme, so docks and menus find the app by its id |

## Nightly

The Nightly channel has its own icon, so a nightly window, taskbar button and bundle are not
mistaken for the stable app. It is the same mark — foreground unchanged, no badge — on a deeper
background, derived from the stable 1024 master (never an upscale):

| File | Where it goes |
|---|---|
| `cadcraft-nightly-1024.png` | the master the `.icns` is generated from |
| `cadcraft-nightly.png` | the Linux nightly tar (`cadcraft-nightly.png` beside the executable) |
| `cadcraft-nightly.ico` | `cadcraft.exe` of a nightly build (`build.rs`) |
| `cadcraft-nightly.icns` | `CADCraft Nightly.app/Contents/Resources`, `CFBundleIconFile cadcraft-nightly` |

`nightly-provenance.json` records the exact transform (which pixels changed, and from which
colour), so the nightly icon can be regenerated or reviewed against the stable one. Regenerating
either set is a deliberate change: check the result at 16 px before replacing a file.
