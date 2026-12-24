## ADDED Requirements

### Requirement: Run one copy at a time
The system SHALL let only one running copy use the saved setup. A second copy SHALL say that the app is already running and where to find it, and MUST NOT change any file.

#### Scenario: Start the app twice
- **WHEN** the app is running and the user starts it again as a second copy
- **THEN** the second copy shows that the app is already running, and quits when its window is closed
