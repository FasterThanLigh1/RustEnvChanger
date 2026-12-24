# EnvChanger

A macOS menu bar app that switches env and config files. It copies the file you choose (`.env.dev`, `config.prod.xml`, ...) over your project's base file, and can put the original back.

## Install

Needs Rust and Apple's Command Line Tools.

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
