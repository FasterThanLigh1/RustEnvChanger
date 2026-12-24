# env-switching Specification

## Purpose

Replaces a project's base file with a chosen variant, or with the project's original, without silently losing any content.

## Requirements

### Requirement: Switch to a variant
The system SHALL replace the base file's contents with an exact copy of the chosen variant and mark that variant active. The variant file SHALL NOT be changed, and the base file SHALL keep its own permissions.

#### Scenario: Switch to dev
- **WHEN** the user chooses `.env.dev` and there are no unsaved edits
- **THEN** the base file is byte-for-byte equal to `.env.dev` without further confirmation
- **AND** `.env.dev` is shown as active

#### Scenario: Variant changed on disk
- **WHEN** the active variant's file has changed since the last switch and the user chooses it again
- **THEN** the base file is updated to the variant's current contents

#### Scenario: Base file is a symbolic link
- **WHEN** the base file is a symbolic link
- **THEN** the linked file's contents are replaced and the link is kept

#### Scenario: Base file was deleted
- **WHEN** the base file no longer exists but its folder does
- **THEN** switching creates it again with the chosen contents

### Requirement: Restore the original
The system SHALL let the user put the original contents back into the base file at any time.

#### Scenario: Restore before pushing
- **WHEN** a variant is active with no unsaved edits and the user chooses Original
- **THEN** the base file is byte-for-byte equal to the saved original
- **AND** Original is shown as active

#### Scenario: Original already active
- **WHEN** Original is active and the user chooses Original
- **THEN** no file is changed

### Requirement: Keep the original up to date
While Original is active, the base file itself is the original. The system SHALL save its current contents as the original immediately before switching to a variant. It MUST NOT replace the saved original while a variant is active.

#### Scenario: Original edited, then switched
- **WHEN** Original is active, the user edits the base file, switches to a variant and then chooses Original
- **THEN** the base file contains the user's edits

#### Scenario: Switching between variants
- **WHEN** the user switches from `.env.dev` to `.env.prod`
- **THEN** the saved original is unchanged

#### Scenario: Original cannot be saved
- **WHEN** the current original cannot be saved
- **THEN** the switch is cancelled and the base file is unchanged

### Requirement: Protect unsaved edits
When a variant is active and the base file differs from what the app last copied into it, the system SHALL ask before replacing it, offering: save the edits to the active variant, discard them, or cancel. If the active variant's file has also changed since the last switch, the prompt SHALL say that saving will overwrite those changes.

#### Scenario: Save edits
- **WHEN** `.env.dev` is active, the base file was edited, and the user chooses `.env.prod` and then saves the edits
- **THEN** `.env.dev` contains the edited contents and the base file contains `.env.prod`

#### Scenario: Discard edits
- **WHEN** the user chooses to discard the edits
- **THEN** the switch completes and `.env.dev` is unchanged

#### Scenario: Cancel
- **WHEN** the user cancels
- **THEN** no file and no active choice is changed

#### Scenario: Edits cannot be saved
- **WHEN** saving the edits to the active variant fails
- **THEN** the switch is cancelled and the base file is unchanged

#### Scenario: Both files changed
- **WHEN** the base file and `.env.dev` have both changed since the last switch
- **THEN** the prompt warns that saving will overwrite the changes in `.env.dev`

### Requirement: Failed switches lose nothing
If a switch fails or is interrupted, the base file SHALL contain either its complete previous contents or its complete new contents, the saved original SHALL be kept, and any error SHALL be shown.

#### Scenario: Variant is missing
- **WHEN** the chosen variant's file no longer exists
- **THEN** the base file and active choice are unchanged and an error names the missing file

#### Scenario: Base file cannot be written
- **WHEN** the base file cannot be replaced
- **THEN** its contents and the active choice are unchanged and an error is shown

#### Scenario: Base file edited during a switch
- **WHEN** another program edits the base file while a switch is being carried out
- **THEN** the edit and the active choice are kept and an error asks the user to try again

#### Scenario: App stops during a switch
- **WHEN** the app stops partway through switching away from Original
- **THEN** the original can still be restored after reopening the app

#### Scenario: App stops while restoring
- **WHEN** the app stops partway through switching back to Original
- **THEN** the saved original is unchanged and can still be restored after reopening the app

### Requirement: Keep saved copies private
Saved copies SHALL be stored outside the user's projects and be readable only by the current macOS user. The system MUST NOT write file contents to logs or error messages.

#### Scenario: Copy permissions
- **WHEN** the app saves a copy of a base file
- **THEN** other macOS user accounts cannot read it
