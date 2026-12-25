# Assets

| File | Use |
|------|-----|
| `logo.svg` | The logo. Edit this one, then export the images below |
| `icon.png` | macOS app icon: 1024 px, with the logo at 824 px in the middle of a transparent canvas |
| `icon.ico` | Windows app icon |
| `window-icon.png` | Window icon on Windows and Linux, a simpler drawing for small sizes |
| `tray.png` | Icon in the Windows and Linux tray |
| `tray-macos.png` | Icon in the macOS menu bar: one color, so the system can adapt it |

`scripts/bundle-macos.sh` turns `icon.png` into the `.icns` file.

## Colors

| Color | Value | Use |
|-------|-------|-----|
| Cobalt | `#2440D8` | The lead color: the button, the wave, links |
| Light cobalt | `#8FA2FF` | The same in the dark window |
| Birch | `#F3DFBB` | The light layers of the logo |
| Glue | `#C98F54` | The dark layers of the logo |
| Walnut | `#3A2415` | Text on birch |
| Paper | `#FEFDFB` | The window |

The window's colors live in `ui/style.css` and at the top of `ui/stage.js`.
