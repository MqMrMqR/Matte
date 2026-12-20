# Assets

- `assets/mark.svg` is an original geometric mark for Matte. The Windows icon is rendered from this file.
- The landscape in `ui/index.html` uses layered SVG shapes. A seeded generator in `ui/app.js` draws the tree line.
- Interface symbols use inline SVG paths. The interface uses system fonts.
- `Preview/` contains captures of the running Windows build with a temporary profile.

Rust packages are pinned in Cargo.lock. Review their licenses when distributing builds.
