> [!IMPORTANT]
> **This project has moved to [Vellayer](https://github.com/MqMrMqR/Vellayer).** Matte now lives in Vellayer as the masking and blackout tool.
> [Download Vellayer for Windows](https://github.com/MqMrMqR/Vellayer/releases/latest) · [Read the guide](https://github.com/MqMrMqR/Vellayer#readme) · [Report an issue](https://github.com/MqMrMqR/Vellayer/issues)
>
> This repository is archived for reference. Future updates and support are available in Vellayer.

[![Matte — Screen masking for Windows. Watch the demo.](Preview/Matte-Key.webp)](#demo)

# Matte

**Windows 10 / 11 · x64 · Rust · Win32 · WebView2**

Cover a scoreboard, a static HUD or a bright toolbar with a movable desktop mask. Lock it to keep clicking through to the app underneath. Save the arrangement for next time, or black out entire displays during a break.

**[Download the Windows installer](https://github.com/MqMrMqR/Matte/releases/latest/download/Matte-Setup-x64.msi)** · **[Portable ZIP](https://github.com/MqMrMqR/Matte/releases/latest/download/Matte-Portable-x64.zip)** · [Release notes](https://github.com/MqMrMqR/Matte/releases/latest) · [Checksums](https://github.com/MqMrMqR/Matte/releases/latest/download/SHA256SUMS.txt)

## Demo

[![Captioned walkthrough showing mask placement, color selection, locking, shortcuts and animation settings](Preview/Demo.webp)](https://github.com/MqMrMqR/Matte/releases/latest/download/Matte-Tour.mp4)

[18-second video with captions](https://github.com/MqMrMqR/Matte/releases/latest/download/Matte-Tour.mp4) · [Quick start](#quick-start) · [Shortcuts](#shortcuts) · [Build](#build) · [Contribute](CONTRIBUTING.md)

## Quick start

1. Run **Matte.exe** from the portable package or install **Matte-Setup-x64.msi** for your Windows account and launch Matte from Start. Both use the [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/).
2. In **Workspace**, select the display. Drag the black rectangle in the illustrated preview. Use arrow keys for one pixel or hold Shift for ten.
3. Set size, opacity and color, or pick a PNG, JPEG, BMP or WebP. Select **Create mask**.
4. Drag the desktop mask to refine its position. Resize from any edge. Double-click the center or select **Unlocked** to lock it. The mask stays borderless in both modes. The lock icon indicates that clicks pass through.
5. Choose **Save layout** and give it a name. **Layouts → Load** restores the group.

**Need the screen back?** Press **Ctrl + Alt + Shift + H** to hide or show all masks. In blackout, press **Esc**, double-click or right-click. Closing the panel keeps Matte in the tray. Use **Quit Matte** to close every window and release shortcuts.

## Animations

Go to **Preferences → Animations**. Pick a style and duration for **Masks** and **Blackout** separately. Click the small landscape to preview a transition and choose **Save preferences**.

| Style | Effect |
| --- | --- |
| Fade | Change opacity smoothly. |
| Wipe | Reveal the surface from the left edge. |
| Curtain | Expand horizontally from the center. |
| Zoom | Expand from the center in both directions. |
| Iris | Open a circle from the center. |
| Off | Show or hide immediately. |

The default is a 240 ms fade. Each slider ranges from 100 to 1000 ms. For instant coverage choose **Off**.

![Separate mask and blackout motion controls](Preview/Preferences.jpg)

## First launch

The three-step guide covers placement, locking and blackout. Choose **Skip tour** to dismiss it or **Preferences → Replay tour** to return later.

![Animated introduction to the three controls](Preview/Tutorial.webp)

## Screenshots

<p>
  <a href="Preview/Workspace.jpg"><img src="Preview/Workspace.jpg" width="32%" alt="New mask editor"></a>
  <a href="Preview/Shortcuts.jpg"><img src="Preview/Shortcuts.jpg" width="32%" alt="Customizable global shortcuts"></a>
  <a href="Preview/Colors.jpg"><img src="Preview/Colors.jpg" width="32%" alt="Custom color with RGB sliders and HEX input"></a>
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

Select a row in **Shortcuts**, press a combination and choose **Save shortcuts**. Select the same row again to cancel recording.

- Tap a single key such as **F8**, **Home** or **Numpad 7**. A global letter binding can interfere with typing in other applications.
- Click **Mouse 3** (middle), **Mouse 4** (back) or **Mouse 5** (forward). To combine inputs, hold the keyboard keys first, then click. Try **Ctrl + Mouse 4** or **Alt + K + Mouse 5**.
- Mouse shortcuts listen for button presses without suppressing the original click. The foreground app can also receive the button. Mouse software that remaps a button may send a different key.
- Windows reserves some shortcuts. A key must be delivered by the keyboard or mouse driver and accepted by Windows. Unnamed keys can appear as a numeric VK code.

Matte rejects duplicates and rolls back changes if Windows rejects a binding.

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

Outputs appear in `dist/`. The installer and executable are unsigned. The [Windows workflow](.github/workflows/windows.yml) checks pushes and pull requests and uploads build artifacts.

## Contribute

| Start here | Try this |
| --- | --- |
| [Interface](ui/) | Check keyboard navigation and high text scaling. |
| [Settings](src/model.rs) | Add a regression test for legacy settings. |
| [Native windows](src/native.rs) | Test lock and restore with a monitor left of the primary. |

Read the [contribution guide](CONTRIBUTING.md), [accessibility notes](ACCESSIBILITY.md), [asset credits](ASSET_SOURCES.md) and [security guidance](SECURITY.md).
