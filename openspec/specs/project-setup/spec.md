# project-setup Specification

## Purpose

Lets users tell the app which file each project uses as its base file and which variant files can replace it, and remembers that setup.

## Requirements

### Requirement: Add a project
The system SHALL let the user add a project by choosing a folder, exactly one existing base file and at least one existing variant file. The project name SHALL default to the folder name and be editable. Files of any type SHALL be accepted.

#### Scenario: Project added
- **WHEN** the user chooses a folder, `.env` as base, and `.env.dev` and `.env.prod` as variants, then saves
- **THEN** the project appears in the main window and the menu bar dropdown with Original active
- **AND** none of the project's files are changed

#### Scenario: Non-env file
- **WHEN** the user chooses `config.xml` as base and `config.prod.xml` as a variant
- **THEN** the project is saved and can be switched like any other

#### Scenario: Incomplete setup
- **WHEN** the user tries to save without a base file or without any variant
- **THEN** the project is not saved and the window says what is missing

### Requirement: Hidden files are selectable
The system SHALL list the files at the top level of the chosen folder, including names starting with a dot, and SHALL let the user choose files from other locations. The user SHALL be able to search the list by name, ignoring upper and lower case. Files marked as base or variant SHALL stay visible during a search.

#### Scenario: Dotfiles listed
- **WHEN** the user chooses a folder containing `.env` and `.env.dev`
- **THEN** both files are listed without changing any macOS setting

#### Scenario: Search the list
- **WHEN** `.env` is marked as base and the user searches for `CONFIG`
- **THEN** only `.env` and the files with `config` in their name are shown

#### Scenario: File in another folder
- **WHEN** the user chooses a file outside the top level of the project folder
- **THEN** it can be used as the base file or a variant

### Requirement: Reject conflicting files
The system SHALL reject a variant that is the same file as the base file, a variant listed twice, and a base file already used by another project. Different paths to the same file, including symbolic links, SHALL count as the same file.

#### Scenario: Base used as variant
- **WHEN** the user chooses the base file as a variant
- **THEN** the choice is rejected with an explanation

#### Scenario: Base already in use
- **WHEN** the user chooses a base file that another project uses as its base
- **THEN** the choice is rejected and the other project is named

### Requirement: Save the original when adding
The system SHALL save a copy of the base file's contents as the project's original when the project is added, and SHALL tell the user that the file's current contents will be used as the original.

#### Scenario: Original saved
- **WHEN** a project is added
- **THEN** a copy of the base file's contents is saved outside the project folder

#### Scenario: Copy cannot be saved
- **WHEN** the copy cannot be saved
- **THEN** the project is not added and the error is shown

### Requirement: Change a project
The system SHALL let the user rename a project and add or remove variants. It SHALL NOT remove the active variant or the last remaining variant. The base file SHALL NOT be changeable after the project is added.

#### Scenario: Remove inactive variant
- **WHEN** the user removes a variant that is not active and is not the only one
- **THEN** it disappears from the project and its file stays on disk

#### Scenario: Remove active variant
- **WHEN** the user tries to remove the active variant
- **THEN** the removal is refused and the user is told to switch first

### Requirement: Remove a project
The system SHALL let the user remove a project without changing any file in it. If Original is not active, the system SHALL first warn that the saved original will be deleted and ask for confirmation.

#### Scenario: Remove while Original is active
- **WHEN** the user removes a project whose active choice is Original
- **THEN** the project and its saved copies are removed from the app and the project's files are unchanged

#### Scenario: Remove while a variant is active
- **WHEN** the user removes a project whose active choice is `.env.dev`
- **THEN** the system warns that the saved original will be deleted
- **AND** nothing is removed unless the user confirms

### Requirement: Remember projects
The system SHALL keep projects and their active choices across restarts. If the saved setup cannot be read, the system SHALL show an error and MUST NOT overwrite it.

#### Scenario: Restart
- **WHEN** the user quits and reopens the app
- **THEN** the same projects and active choices are shown

#### Scenario: Unreadable setup
- **WHEN** the saved setup is damaged
- **THEN** the app shows an error with the file's location and leaves the file unchanged
