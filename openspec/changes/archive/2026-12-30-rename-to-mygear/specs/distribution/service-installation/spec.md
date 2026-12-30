# Spec Delta

## MODIFIED Requirements

### Requirement: Persistent directories

Installers SHALL save the resolved XDG config, data and state directories in the `mygeard.service` systemd user unit and its drop-in on Linux, or the `com.sergey-tihon.mygear` LaunchAgent plist on macOS, as applicable.

#### Scenario: Custom config directory

- **WHEN** the installing shell sets an absolute `XDG_CONFIG_HOME`
- **THEN** the service later finds the same configuration

## ADDED Requirements

### Requirement: Manual rename cutover

Installers MUST NOT automatically migrate or delete legacy installations, or start or enable either service.

#### Scenario: Existing legacy installation

- **WHEN** an installer runs on a system with a legacy installation
- **THEN** it leaves the legacy binaries, configuration, drivers, state and service definitions untouched
