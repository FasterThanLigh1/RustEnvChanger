# menu-bar Specification

## Purpose

Gives users a menu bar item that shows which environment is active and switches it without opening the main window.

## Requirements

### Requirement: Show a menu bar item
The system SHALL show a menu bar item with an icon while it is running, and SHALL NOT show a Dock icon. After a switch, the item SHALL also show the active choice of the most recently switched project, shortened if it is long.

#### Scenario: Label after switching
- **WHEN** the user switches a project to `.env.dev`
- **THEN** the menu bar item shows `.env.dev`

#### Scenario: No projects
- **WHEN** no project has been added
- **THEN** the item shows only its icon, and its dropdown offers Manage Projects and Quit

### Requirement: Switch from the dropdown
The dropdown SHALL list every project by name with its variants and Original beneath it, and SHALL put a checkmark on each project's active choice. Choosing an entry SHALL start that switch immediately.

#### Scenario: One-click switch
- **WHEN** the user opens the dropdown and chooses `.env.prod` under a project
- **THEN** that project switches to `.env.prod`, the checkmark moves to it, and other projects are unchanged

#### Scenario: Cancelled or failed switch
- **WHEN** a switch is cancelled or fails
- **THEN** the checkmark stays on the previous active choice

#### Scenario: Variants with the same file name
- **WHEN** a project has two variants with the same file name in different folders
- **THEN** each entry also shows its folder

### Requirement: Ask and report in the main window
When a switch started from the dropdown needs an answer or fails, the system SHALL bring the main window to the front and show the question or error there.

#### Scenario: Window is closed
- **WHEN** the main window is closed and a switch from the dropdown finds unsaved edits
- **THEN** the main window opens and shows the unsaved edits prompt

### Requirement: Control the app from the dropdown
The dropdown SHALL include Manage Projects, which opens the main window, and Quit. Closing the main window SHALL leave the app running in the menu bar.

#### Scenario: Close and reopen
- **WHEN** the user closes the main window and then chooses Manage Projects
- **THEN** the window opens again

#### Scenario: Quit
- **WHEN** the user chooses Quit
- **THEN** the app exits and no project file is changed
