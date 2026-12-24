## Context

The repository has no code yet. A throwaway test on the target Mac showed:

- GPUI 0.3.0 and `tray-icon` 0.29 run together: menu choices reach GPUI, the window repaints, and it can be closed and reopened. The user confirmed that the item and its menu are visible.
- With GPUI's `runtime_shaders` feature, the app builds with only the Command Line Tools.
- GPUI's file picker has no option to show hidden files, and macOS hides dotfiles by default.
- GPUI stops drawing while a window is fully covered. State must therefore never depend on rendering.

See proposal.md for motivation and `specs/` for required behaviour.

## Goals / Non-Goals

**Goals:**

- Keep all file logic free of UI code so it can be tested on temporary folders.
- Make every step of a switch safe to interrupt.

**Non-Goals:**

- Watching files in the background. Edits are checked when the user switches.
- Hiding `tray-icon` or GPUI behind our own abstraction for later platforms.

## Decisions

### One crate, four source files

- `store.rs`: projects, saved state and all file operations. No GPUI.
- `tray.rs`: builds the menu and maps menu ids to actions.
- `text_field.rs`: the project name field.
- `main.rs`: GPUI startup, main window and prompts.

### Saved data

Everything lives in `~/Library/Application Support/EnvChanger/`, a folder with mode `0700`:

- `projects.json`: for each project an id, name, folder, base path, variant paths and active choice, plus the id of the last switched project.
- `<project id>/original`: the saved original.
- `<project id>/applied`: exactly what the app last copied into the base file.

Files are written with mode `0600`. Ids come from a counter in `projects.json` that is never reused. Paths are resolved with `canonicalize` when added, so symbolic links are kept and duplicates are detected.

*Alternative:* keeping backups beside the base file. Rejected because secrets could be committed.

### Detecting edits by comparing with `applied`

While a variant is active, the base file has unsaved edits if its bytes differ from `applied`. The variant has changed if its bytes differ from `applied`. A missing base file has no edits to protect.

*Alternatives:* comparing the base file directly with the variant cannot tell which one changed. Hashes would need another dependency, and these files are small.

### Order of a switch

1. Read the target (variant or `original`) into memory. Stop on error.
2. If a variant is active and the base file has unsaved edits, return "needs a decision" to the UI. Continue only on save or discard. Save writes the edits to the active variant. If the target is that same variant, use the saved contents as the target.
3. If Original is active, copy the base file to `original`. If the base file is missing, keep the existing copy.
4. To a variant: write `applied`, then save the new active choice in `projects.json`, then replace the base file.
   To Original: replace the base file first, then save the new active choice.

If a write in step 4 returns an error, the earlier writes are put back.

The two orders differ on purpose. If the app stops partway, the saved state must never say that Original is active while the base file holds a variant, because the next switch would save that variant over the real original. With these orders an interrupted switch at worst looks like an edited base file, and the user is asked.

The answer to a prompt only counts for the exact contents the user was asked about. If either file changed while the prompt was open, the user is asked again.

The base file is also compared once more right before it is replaced, because the earlier writes can take a while on a busy disk. If it was edited in the meantime, the switch is undone and the user is told to try again.

### Replacing files

Write to a temporary file in the same folder, copy the existing file's permissions, then rename it over the target. This uses the `tempfile` crate, whose files start as `0600`. All writes go through this one helper.

*Alternative:* `fs::copy`. Rejected because an interruption can leave a half-written file.

### Menu

The menu is flat: a disabled project name, its variants, Original, then a separator. Flat keeps every switch to one click after opening; submenus would add a step. The whole menu is rebuilt from the store after every change, because native check items toggle themselves when clicked, even if the switch is then cancelled.

Menu events are sent through a channel to a GPUI foreground task. Switches run there one at a time, and further choices are ignored while a prompt is open.

The label is limited to 12 characters because macOS hides wide items when the menu bar is full.

### Main window

GPUI has no ready-made text field, so the name needs a small one. It supports input methods such as Vietnamese Telex, but the cursor always stays at the end. The folder is chosen with GPUI's picker, then the app lists the files itself so that dotfiles are visible. "Choose Other File…" opens the picker, with a hint that Cmd+Shift+. shows hidden files.

Prompts and errors use `Window::prompt`, opening the window first if needed.

### Packaging

A short shell script builds the release binary and creates `EnvChanger.app` with `LSUIElement` set, so no Dock icon appears at launch, and an ad-hoc signature. This is enough for personal use.

### Dependencies

`gpui`, `gpui_platform`, `tray-icon`, `futures`, `serde`, `serde_json`, `dirs`, `tempfile`. GPUI already pulls in most of them. `Cargo.lock` is committed.

## Risks / Trade-offs

- [GPUI is pre-1.0 and may break on upgrade] → Commit `Cargo.lock` and upgrade on purpose.
- [The item can be hidden when the menu bar is full] → Icon plus a short label. A global shortcut can follow if needed.
- [A git pull or checkout changes the base file while a variant is active] → It is treated as unsaved edits, so the user is asked. The saved original can still be older than the repository's version, so restore the original before pulling.
- [The base file already holds dev or prod values when the project is added] → The window says that the current contents become the original.
- [Saved copies contain secrets in plain text] → Private permissions and storage outside the projects, matching how the env files are already stored.
- [Two copies of the app could overwrite each other's state] → macOS normally opens an app bundle only once. Accepted for v1.
- [Replacing a file by rename drops extended attributes and hard links] → Accepted, since config files rarely use them.
- [An ad-hoc signature triggers a warning on other Macs] → Accepted for personal use. Sharing the app needs notarization.
