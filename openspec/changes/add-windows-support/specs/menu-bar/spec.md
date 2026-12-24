## MODIFIED Requirements

### Requirement: Show a menu bar item
The system SHALL show an item with an icon while it is running: in the menu bar on macOS, and in the notification area on Windows. On macOS it SHALL NOT show a Dock icon, and after a switch the item SHALL also show the active choice of the most recently switched project, shortened if it is long. On both systems, pointing at the item SHALL show that project's name and active choice.

#### Scenario: Label after switching
- **WHEN** the user switches a project to `.env.dev` on macOS
- **THEN** the menu bar item shows `.env.dev`

#### Scenario: Tooltip after switching
- **WHEN** the user switches the project `app` to `.env.dev` and points at the item
- **THEN** the tooltip names `app` and `.env.dev`

#### Scenario: No projects
- **WHEN** no project has been added
- **THEN** the item shows only its icon, and its dropdown offers Manage Projects and Quit

#### Scenario: Windows notification area
- **WHEN** the app runs on Windows and the user clicks its icon
- **THEN** the dropdown opens

## ADDED Requirements

### Requirement: Place the window near the icon on Windows
On Windows, the main window SHALL open in the bottom right corner of the main screen without covering the taskbar.

#### Scenario: Open the window on Windows
- **WHEN** the user chooses Manage Projects on Windows
- **THEN** the window opens in the bottom right corner, above the taskbar
