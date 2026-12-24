## 1. Prove the build

- [x] 1.1 Make `store.rs` compile on both systems, using `dunce` and the local data folder, with Unix-only checks limited to Unix
- [x] 1.2 Add the GitHub workflow that tests, builds and keeps the `.exe`; confirm it passes

## 2. Windows behaviour

- [x] 2.1 Allow one running copy, with a test, and show errors without an icon
- [x] 2.2 Add the tooltip and Windows icon colours, and keep running without a window
- [x] 2.3 Open the window at the bottom right on Windows, and use Ctrl shortcuts there
- [x] 2.4 Add the `.exe` icon, link the C runtime, and hide the console

## 3. Release

- [x] 3.1 Make `release.sh` wait for the Windows build and publish both files
- [x] 3.2 Update the README and release notes for Windows

## 4. Check

- [x] 4.1 Run the `.exe` on a GitHub Windows machine and look at screenshots of the icon, menu and window
- [x] 4.2 Run the tests and check the macOS app again
- [ ] 4.3 Try the `.exe` on a real Windows PC
