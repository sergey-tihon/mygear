# Spec Delta

## MODIFIED Requirements

### Requirement: Menu-bar client

The `MyGear.app` bundle SHALL display as MyGear, use bundle ID `com.sergey-tihon.mygear.tray`, and run as a menu-bar item with no window or Dock icon on Apple Silicon macOS. Quitting it MUST NOT stop the daemon.

#### Scenario: Quit Tray

- **WHEN** the user chooses Quit Tray
- **THEN** the menu item disappears and the daemon keeps running
