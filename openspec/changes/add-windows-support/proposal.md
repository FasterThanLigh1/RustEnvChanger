## Why

EnvChanger only runs on macOS, but people on Windows switch env files too. Its main libraries support Windows, so most of the app can be reused.

## What Changes

- Run on Windows 10 and later (64-bit), with an icon in the notification area at the bottom right of the screen.
- Clicking the icon opens the same menu as on macOS. Manage Projects opens a small window in the bottom right corner.
- Refuse to run two copies at once, on both systems, so they cannot overwrite each other's saved state.
- Publish a single `EnvChanger-vX.Y.Z.exe` that needs no installer, next to the `.dmg` in each GitHub release. `./release.sh` stays the only command.
- Build and test on GitHub's Windows machines on every push.

Not included: an installer, starting with Windows, a signing certificate, and a separate ARM build.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `menu-bar`: the item and window placement on Windows.
- `env-switching`: when permissions apply, and where saved copies are kept on Windows.
- `project-setup`: only one running copy may change the saved setup.

## Impact

- `src/store.rs`: Mac-only permission code, paths and tests. `src/main.rs`, `src/tray.rs`, `src/text_field.rs`: placement, icon, tooltip and Ctrl shortcuts.
- New GitHub Actions workflow, app icon and build script. `release.sh` waits for the Windows build.
- New direct dependencies `dunce` and `embed-resource`, both already used by GPUI.
