## MODIFIED Requirements

### Requirement: Keep saved copies private
Saved copies SHALL be stored outside the user's projects, in a folder that other standard user accounts cannot read. They SHALL stay on the computer and not follow a Windows roaming profile. The system MUST NOT write file contents to logs or error messages.

#### Scenario: Copy permissions
- **WHEN** the app saves a copy of a base file
- **THEN** other standard user accounts on the computer cannot read it
