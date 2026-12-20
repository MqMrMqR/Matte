<img src="assets/mark.svg" width="64" alt="Matte logo">

# Matte

**Windows 10 / 11 · x64 · Rust · Win32 · WebView2**

Cover a scoreboard, a static HUD or a bright toolbar with a movable desktop mask. Lock it to keep clicking through to the app underneath. Save the arrangement for next time, or black out entire displays during a break.

[Quick start](#quick-start) · [Shortcuts](#shortcuts) · [Build](#build) · [Release notes](CHANGELOG.md) · [Contribute](CONTRIBUTING.md)

![Matte with a black mask covering the top left corner of the illustrated display](Preview/Active.jpg)

## Quick start

1. Run **Matte.exe** from the portable package or install **Matte-1.0.0-x64.msi** for your Windows account and launch Matte from Start. Both use the [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/).
2. In **Workspace**, select the display. Drag the black rectangle in the illustrated preview. Use arrow keys for one pixel or hold Shift for ten.
3. Set size, opacity and color, or pick a PNG, JPEG, BMP or WebP. Select **Create mask**.
4. Drag the desktop mask to refine its position. Resize from any edge. Double-click the center or select **Unlocked** to lock it. The orange border disappears and mouse clicks pass through.
5. Choose **Save layout** and give it a name. **Layouts → Load** restores the group.

**Need the screen back?** Press **Ctrl + Alt + Shift + H** to hide or show all masks. In blackout, press **Esc**, double-click or right-click. Closing the panel keeps Matte in the tray. Use **Quit Matte** to close every window and release shortcuts.

## Screenshots

<p>
  <a href="Preview/Workspace.jpg"><img src="Preview/Workspace.jpg" width="32%" alt="New mask editor"></a>
  <a href="Preview/Shortcuts.jpg"><img src="Preview/Shortcuts.jpg" width="32%" alt="Customizable global shortcuts"></a>
  <a href="Preview/Preferences.jpg"><img src="Preview/Preferences.jpg" width="32%" alt="Blackout timer, tray and exclusion settings"></a>
</p>

The landscape helps you position masks without capturing the desktop. Image masks appear as stripes in the editor and use the actual picture on the desktop.

## Shortcuts

Hold **Ctrl + Alt + Shift**, then press one letter.

| Key | Action |
| --- | --- |
| O | Create a mask using saved defaults on the display under the pointer |
| F | Toggle blackout |
| E | Close the most recent mask |
| L | Lock or unlock the most recent mask |
| S | Open the control panel |
| H | Hide or show every mask |

Select a row in **Shortcuts**, press a combination and choose **Save shortcuts**. Matte rejects duplicates and rolls back changes if Windows rejects a binding.

**Preferences → Shortcut exclusions** accepts executable names separated by commas, such as `game.exe, editor.exe`. Select **Focused** or **Running**. Matte ignores matching shortcut actions while the condition holds. Windows may still reserve the combinations. Blackout exits remain available.

## Using masks

| Goal | How |
| --- | --- |
| Cover a static HUD | Use black at 100% opacity and enable **Click through**. Test in windowed or borderless mode. |
| Dim a bright panel | Lower opacity and pick a color swatch or use the custom color wheel. |
| Edit a locked mask | Choose **Edit** on its row. If a mask covers Matte, hide all masks first. |
| Reuse a setup | Save up to 32 named layouts with up to 32 masks each. Loading replaces the active set after confirmation. |
| Take a break | Set a timer in minutes under **Preferences**, then select **Blackout**. Zero keeps the screen black until you exit. |
| Cover one display | Disable **Cover all displays** and press the blackout shortcut while pointing at the target display. |

Right-click an unlocked desktop mask for quick controls. Layouts store physical pixel coordinates. Matte fits restored masks to the nearest connected display. Keep image files in place. If an image cannot load, restoring the layout leaves your current masks intact.

## Local data and limitations

- Preferences and layouts live in `%LOCALAPPDATA%\Matte\settings.json`. WebView2 keeps a separate profile in the same folder. Layouts contain local image paths. Keep this folder out of bug reports.
- **Preferences → Import from NoirShield** reads previous settings once. The original file, sign-in entry and update feed stay untouched. Conflicting legacy shortcuts leave your current bindings in place.
- Launch at sign-in uses the current user's Windows Run entry. Disable it before moving a portable executable or uninstalling. Both builds share settings.
- Matte embeds its interface and artwork. It has no account, analytics, game injection or automatic updater. Quit Matte before replacing the executable or installing a newer MSI.
- Masks are visual aids. Some recorders, exclusive fullscreen apps and protected surfaces may omit them. Check the actual recording before sharing sensitive content. Blackout does not lock Windows, turn off the monitor or guarantee against OLED wear.

## Build

Use stable Rust for **x86_64-pc-windows-msvc**, Visual Studio C++ Build Tools, Windows SDK and WebView2 Runtime. No Node build step is required.

```powershell
cargo run --release --locked
```

The executable is written to `target\release\matte.exe`. To package a portable ZIP, per-user MSI and SHA-256 checksums, install the WiX 4 CLI with a .NET SDK.

```powershell
dotnet tool install wix --version 4.0.6 --tool-path target/tools
./scripts/package.ps1 -Wix ./target/tools/wix.exe
```

Outputs appear in `dist/`. Local builds are unsigned. The [Windows workflow](.github/workflows/windows.yml) checks pushes and pull requests and uploads build artifacts.

## Contribute

| Start here | Try this |
| --- | --- |
| [Interface](ui/) | Check keyboard navigation and high text scaling. |
| [Settings](src/model.rs) | Add a regression test for legacy settings. |
| [Native windows](src/native.rs) | Test lock and restore with a monitor left of the primary. |

Read the [contribution guide](CONTRIBUTING.md), [accessibility notes](ACCESSIBILITY.md), [asset credits](ASSET_SOURCES.md) and [security guidance](SECURITY.md).
