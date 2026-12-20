# Release notes

## 1.1.0 · First public release

- Removed the edit-mode border from desktop masks.
- Added independent Fade, Wipe, Curtain, Zoom and Iris transitions with duration controls, preview and Off.
- Added single-key shortcuts and combinations with middle and side mouse buttons.
- Added a first-run tour with replay, fixed swatch proportions and added a HEX and RGB picker.
- Added a branded per-user setup wizard with installation folder selection and an optional launch action.
- Included a captioned video, portable package and SHA-256 manifest.

## 1.0.0 · Local preview

First Windows x64 release of Matte. The native window manager, input handling, settings and tray integration are written in Rust.

- Position a mask on a scaled display preview. Nudge it by one or ten pixels with the keyboard.
- Save groups of masks as named layouts, including image paths and click-through state.
- Duplicate a mask, edit any mask, or temporarily hide the entire group.
- Record shortcuts and roll back changes when Windows rejects a binding.
- End a blackout with a timer, Escape, a double-click or a right-click.
- Import local NoirShield settings on demand. The old startup entry and update feed stay separate.

### Distribution

The portable executable and per-user MSI share the same settings. Install newer packages manually after quitting Matte. No update server or code-signing identity is bundled.
