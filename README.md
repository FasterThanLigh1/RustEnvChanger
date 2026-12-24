# EnvChanger

A macOS menu bar app that switches env and config files. It copies the file you choose (`.env.dev`, `config.prod.xml`, ...) over your project's base file, and can put the original back.

## Install

1. Download the `.dmg` from the [latest release](https://github.com/FasterThanLigh1/RustEnvChanger/releases/latest), open it, and drag EnvChanger to Applications.
2. Open EnvChanger. macOS blocks it the first time because the app is not notarized by Apple.
3. Go to **System Settings > Privacy & Security**, scroll down and click **Open Anyway**.

It needs macOS 12 or later, on Apple Silicon or Intel. It has only been tested on macOS 27.

To build it yourself you need Rust and Apple's Command Line Tools:

```
./bundle.sh
cp -R EnvChanger.app /Applications/
```

## Use

1. Open the app and choose **Add Project…**, then the project folder.
2. Mark one file as **Base** and the others as **Variant**, then save. What the base file holds now becomes the original.
3. Switch from the menu bar. Choose **Original** before you commit, push or pull.

If you edited the base file while a variant was active, the app asks before replacing it. Edits made while Original is active become part of the original.

## Saved copies

Projects and copies of your base files are kept in `~/Library/Application Support/EnvChanger/`. The copies are plain text and can contain secrets. Only your macOS user can read them.

## Develop

`cargo test` runs the tests. `src/store.rs` holds all file handling, and the rest is UI.

## Release

```
./release.sh v1.0.1
```

This sets the version, runs the tests, builds the `.dmg`, then pushes a tag and publishes a GitHub release. It needs a clean `main` that matches GitHub, and the `gh` command signed in.
