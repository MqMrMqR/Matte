# Release notes

## 1.0.0

First Windows x64 release of Matte. The native window manager, input handling, settings and tray integration are written in Rust.

- Position a mask on a scaled display preview. Nudge it by one or ten pixels with the keyboard.
- Save groups of masks as named layouts, including image paths and click-through state.
- Duplicate a mask, edit any mask, or temporarily hide the entire group.
- Record shortcuts and roll back changes when Windows rejects a binding.
- End a blackout with a timer, Escape, a double-click or a right-click.
- Import local NoirShield settings on demand. The old startup entry and update feed stay separate.

### Distribution

The portable executable and per-user MSI share the same settings. Install newer packages manually after quitting Matte. No update server or code-signing identity is bundled.
