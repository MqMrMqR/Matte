# Contributing to Matte

Use a focused branch. For bugs, include a minimal reproducible case and the expected behavior. Keep discussions respectful and use synthetic examples.

## Source map

- `src/main.rs` owns the controller, WebView2 bridge, layout changes and settings transactions.
- `src/native.rs` handles Win32, painting, hotkeys, hit testing and window lifetimes. Native callbacks queue messages to avoid borrowing the controller during nested message loops.
- `src/model.rs` validates masks, parses shortcuts, filters executable names and imports preferences.
- `ui/` contains embedded HTML, CSS and JavaScript. Keep the illustrated preview independent of desktop capture.
- `scripts/` builds the MSI and portable package.

## Before opening a pull request

```powershell
cargo fmt --check
cargo clippy --locked --release --all-targets -- -D warnings
cargo test --locked --release
cargo build --locked --release
```

The native tests create hidden windows. When changing the interface or window manager, check these steps on a Windows desktop.

1. Open Matte twice. Check that the existing panel returns.
2. Create two masks. Resize one, lock it and click a harmless control underneath. Hide and show both.
3. Save a layout, quit and reopen. Load it and check both positions. Repeat with a display detached if available.
4. Check Esc and double-click exits. Test a one-minute timer on a single display before testing multiple displays.
5. Record a shortcut and try a duplicate. Verify the previous bindings still work after a failed save.
6. Close the panel, reopen from the tray and select Quit. Verify the shortcuts are released.

Attach screenshots with synthetic content for visual changes. Keep user settings, signing keys, WebView profiles and binaries out of commits.
