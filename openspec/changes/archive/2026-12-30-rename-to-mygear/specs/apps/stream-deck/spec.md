# Spec Delta

## MODIFIED Requirements

### Requirement: Two generic actions

The MyGear plugin (`com.sergey-tihon.mygear`) SHALL provide Key (`com.sergey-tihon.mygear.key`) and Dial (`com.sergey-tihon.mygear.dial`) for Stream Deck 7.1 or later on macOS. It MUST NOT contain monitor-specific actions or access hardware.

#### Scenario: MoonHalo control

- **WHEN** the user wants to rotate brightness and press to toggle power
- **THEN** they configure a generic Dial with two characteristics of the same device

### Requirement: Breaking cutover

Synapsed (`com.sergey-tihon.synapsed`) and Monitor Control (`com.sergey-tihon.streamdeck-monitor-control`) action IDs and settings SHALL NOT be aliased or migrated. Users are told to remove the old plugins, add MyGear Key or Dial, and bind them explicitly.

#### Scenario: Upgrade from Monitor Control

- **WHEN** the user installs the new plugin
- **THEN** documentation tells them to remove the old one so two writers do not run

#### Scenario: Upgrade from Synapsed

- **WHEN** a user installs MyGear with a Synapsed Key or Dial on an existing profile
- **THEN** the old binding does not transfer; a newly added MyGear action shows Configure until explicitly bound
