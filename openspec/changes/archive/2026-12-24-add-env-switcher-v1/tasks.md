## 1. Setup

- [x] 1.1 Create the Rust crate with the dependencies from design.md, a `.gitignore` for `target/` and the app bundle, and a committed `Cargo.lock`; confirm it builds

## 2. File logic (`store.rs`)

- [x] 2.1 Add the safe replace helper: temporary file, permissions, rename; test exact bytes, kept permissions, and that a failed write leaves the target unchanged
- [x] 2.2 Load and save `projects.json` with private permissions; test a round trip, a missing file, and that a damaged file is reported and left unchanged
- [x] 2.3 Add, rename and remove projects and variants with every rule in the project-setup spec; test each rejection, including symbolic links
- [x] 2.4 Implement switching and restoring in the order given in design.md, including the save, discard and cancel decisions
- [x] 2.5 Test every env-switching scenario on temporary folders, including a simulated stop before every write and an edit made while a prompt is open

## 3. Menu bar (`tray.rs`)

- [x] 3.1 Add the icon and shortened label, and run without a Dock icon
- [x] 3.2 Build the dropdown from the store with checkmarks and folder names for duplicates; test the label and duplicate name logic
- [x] 3.3 Connect menu choices to switching, rebuild the menu after every result, and ignore choices while a prompt is open

## 4. Main window (`main.rs`)

- [x] 4.1 Show the project list with active choices, and support closing and reopening the window
- [x] 4.2 Add the project form: folder picker, file list with dotfiles, Choose Other File, name field, and the note about the original
- [x] 4.3 Add renaming, adding and removing variants, and removing projects with the warning
- [x] 4.4 Add the unsaved edits prompt and error messages, opening the window when needed

## 5. Package and check

- [x] 5.1 Add the script that builds `EnvChanger.app`
- [x] 5.2 Add a short README: build, install, use, and where saved copies are stored
- [x] 5.3 Run all tests, then check the packaged app by hand with sample `.env` and `.xml` projects: add, switch, edit and save, edit and discard, cancel, restore, restart, close and reopen, quit
