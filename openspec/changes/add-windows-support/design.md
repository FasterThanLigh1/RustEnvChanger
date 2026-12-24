## Context

The app was written for macOS. `store.rs` uses Unix permissions, and GPUI, `tray-icon` and `tempfile` all support Windows. The Mac used for development has no Windows resource compiler, so Windows builds run on GitHub.

## Goals / Non-Goals

**Goals:**

- One code base, with system-specific code only where behaviour really differs.
- The same file safety tests pass on both systems.

**Non-Goals:**

- Matching the native look of each system.

## Decisions

### Saved data and permissions

Data moves from `dirs::data_dir` to `dirs::data_local_dir`. On macOS this is the same folder. On Windows it is `%LOCALAPPDATA%\EnvChanger`, which Windows already keeps private to the user and does not roam. Unix modes are only set on Unix.

### Replacing files

The existing helper works on Windows: `tempfile` renames over the target in one step. If another program has the file open without sharing it, the rename fails and the switch is undone with an error, which is what the spec asks for.

### Paths

`fs::canonicalize` returns paths such as `\\?\C:\app` on Windows, which look broken and confuse some programs. `dunce::canonicalize` returns normal paths and is identical on macOS.

### One running copy

The app holds a lock on a file in its data folder while it runs, using the standard library's `File::try_lock`. The system releases it even after a crash. When the lock is taken or the setup is damaged, the app shows the error in a window without an item in the menu bar, and quits when that window closes.

### Notification area

Windows cannot show text beside the icon, so the active choice goes in the tooltip. The macOS icon is a black shape that macOS recolours. Windows does not, so there it is white on blue. `App::set_quit_mode(Explicit)` keeps the app running without a window, which is not GPUI's default on Windows.

### The `.exe`

- Built for `x86_64-pc-windows-msvc` with the C runtime linked in, so it runs without installing anything else. ARM PCs run it through emulation.
- `windows_subsystem = "windows"` avoids a console window.
- `build.rs` adds the icon with `embed-resource`.

### Releases

The workflow runs on every branch push, runs the tests and keeps the `.exe` as an artifact. `release.sh` pushes the version commit, waits for that commit's Windows build, downloads the `.exe`, and only then tags and publishes both files together. A failed Windows build therefore leaves no tag and no half-finished release.

*Alternative:* let the workflow add the `.exe` to a published release. Rejected because the release would be incomplete for a while, and the workflow would need write access.

## Risks / Trade-offs

- [The real tray icon cannot be fully checked by automated tests] → Try the `.exe` on a real PC before publishing.
- [SmartScreen warns about unsigned programs] → Explain it in the README and release notes.
- [The icon starts hidden behind `^`] → Explain it in the README.
- [Replacing a file by rename drops a custom Windows permission list or hidden flag on that file] → Accepted. The new file inherits the folder's permissions.
