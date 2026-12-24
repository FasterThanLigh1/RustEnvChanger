# EnvChanger

A small app for macOS and Windows that switches env and config files from the menu bar or the notification area. It copies the file you choose (`.env.dev`, `config.prod.xml`, ...) over your project's base file, and can put the original back.

## Install on a Mac

1. Download the `.dmg` from the [latest release](https://github.com/FasterThanLigh1/RustEnvChanger/releases/latest), open it, and drag EnvChanger to Applications.
2. Open EnvChanger. macOS blocks it the first time because the app is not notarized by Apple.
3. Go to **System Settings > Privacy & Security**, scroll down and click **Open Anyway**.

It needs macOS 12 or later, on Apple Silicon or Intel. It has only been tested on macOS 27.

To build it yourself on a Mac you need Rust and Apple's Command Line Tools:

```
./bundle.sh
cp -R EnvChanger.app /Applications/
```

## Install on Windows

1. Download the `.exe` from the [latest release](https://github.com/FasterThanLigh1/RustEnvChanger/releases/latest) and put it where you want to keep it. There is no installer.
2. Open it. If Windows says it protected your PC, click **More info > Run anyway**. This appears because the app is not signed.
3. Look for the blue icon near the clock. If it is behind the **^** arrow, drag it next to the clock.

It needs 64-bit Windows 10 or later. To build it yourself, run `cargo build --release`.

## Use

1. Open the app and choose **Add Project…**, then the project folder.
2. Mark one file as **Base** and the others as **Variant**, then save. What the base file holds now becomes the original.
3. Click the icon and choose a file to switch. Choose **Original** before you commit, push or pull.

If you edited the base file while a variant was active, the app asks before replacing it. Edits made while Original is active become part of the original.

## Saved copies

Projects and copies of your base files are kept in `~/Library/Application Support/EnvChanger/` on a Mac and `%LOCALAPPDATA%\EnvChanger` on Windows. The copies are plain text and can contain secrets. Other standard users of the computer cannot read them.

## Develop

`cargo test` runs the tests. `src/store.rs` holds all file handling, and the rest is UI.

## Release

```
./release.sh v1.0.1
```

This sets the version, runs the tests, builds the `.dmg`, waits for GitHub to build the Windows `.exe`, then pushes a tag and publishes both files. It needs a clean `main` that matches GitHub, and the `gh` command signed in.
