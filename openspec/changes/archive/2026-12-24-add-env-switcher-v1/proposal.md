## Why

Switching a project between environments (dev, prod, ...) means copying one config file over another by hand, which is slow and makes it easy to lose edits or push the wrong file. A menu bar app can do the copy in one click and always bring the original back.

## What Changes

- New macOS menu bar app, written in Rust.
- Add a project by choosing its folder, one base file (e.g. `.env`) and one or more variant files (e.g. `.env.dev`, `.env.prod`). Any file type works; contents are copied as-is.
- Choose a variant from the menu bar to copy it over the base file immediately.
- Choose **Original** to put the project's own version of the base file back, for example before pushing code.
- If the base file was edited since the last switch, ask before overwriting it.
- A main window to add, change and remove projects.

Not in v1: editing or comparing env files, encryption, sync, restarting dev servers, global keyboard shortcuts, launch at login, special colours for prod, several base files in one project (add a second project instead), Windows and Linux.

## Capabilities

### New Capabilities

- `project-setup`: Adding, changing, removing and remembering projects with their base and variant files.
- `env-switching`: Copying a variant over the base file, restoring the original, and protecting unsaved edits.
- `menu-bar`: The menu bar item and dropdown used for fast switching.

### Modified Capabilities

None.

## Impact

- New Rust application; the repository has no code yet.
- Dependencies: `gpui`, `gpui_platform`, `tray-icon`, and small helpers for JSON, the config folder and safe file replacement.
- The app overwrites base files in the user's projects. It also keeps copies of them, which may contain secrets, in its own folder outside those projects.
