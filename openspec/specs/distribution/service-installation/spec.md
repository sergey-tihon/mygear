# Service installation Specification

## Purpose

Installs the MyGear daemon, drivers and user service without elevated rights or unexpected changes to the user's system.

## Requirements

### Requirement: Explicit user installation

Installers SHALL refuse to run as root and MUST NOT start or enable the service, use sudo or change device permissions.

#### Scenario: Run as root

- **WHEN** the installer runs with user ID 0
- **THEN** it exits with an error before changing files

#### Scenario: Installation finishes

- **WHEN** installation succeeds
- **THEN** the output says the service was not started

### Requirement: Configuration preservation

Installation SHALL keep an existing daemon configuration and create a default one, readable only by the user, only when none exists on Linux.

#### Scenario: Upgrade

- **WHEN** `config.toml` already exists
- **THEN** it is unchanged and the installer says it was kept

### Requirement: Linux driver selection

The Linux installer SHALL install `generic-ddc`, install `benq-rd280u` unless `--generic-only` is given, and install `ikea-idasen` only with `--idasen`. Unrelated installed packages MUST NOT be removed.

#### Scenario: Generic only on a new system

- **WHEN** the installer runs with `--generic-only`
- **THEN** only the generic driver is installed

#### Scenario: Third-party driver present

- **WHEN** another package is in the driver directory
- **THEN** it is unchanged

#### Scenario: Generic only over an existing BenQ driver

- **WHEN** `benq-rd280u` is already installed and `--generic-only` is used
- **THEN** the existing package is not removed or updated

### Requirement: Persistent directories

Installers SHALL save the resolved XDG config, data and state directories in the `mygeard.service` systemd user unit and its drop-in on Linux, or the `com.sergey-tihon.mygear` LaunchAgent plist on macOS, as applicable.

#### Scenario: Custom config directory

- **WHEN** the installing shell sets an absolute `XDG_CONFIG_HOME`
- **THEN** the service later finds the same configuration

### Requirement: Optional Omarchy widget

The Linux installer SHALL install the widget only when Omarchy is detected and `--no-omarchy` is absent, and MUST leave enabling it to the user.

#### Scenario: Omarchy not present

- **WHEN** the Omarchy configuration directory does not exist
- **THEN** installation succeeds without the widget

### Requirement: Display access diagnosis

The Linux installer SHALL warn when no I2C device is readable and writable by the user.

#### Scenario: No display access

- **WHEN** every I2C device is inaccessible
- **THEN** the installer warns, changes no permission and still completes

### Requirement: LaunchAgent creation

The macOS installer SHALL require absolute paths, an existing executable and an existing configuration, and MUST NOT overwrite an existing LaunchAgent.

#### Scenario: LaunchAgent exists

- **WHEN** the output file already exists
- **THEN** the installer fails and leaves it unchanged

### Requirement: Service restart policy

The Linux service SHALL restart after a failure, and the macOS service SHALL be kept running while loaded.

#### Scenario: Daemon crashes on Linux

- **WHEN** the daemon exits with a failure
- **THEN** systemd starts it again after two seconds

### Requirement: Manual rename cutover

Installers MUST NOT automatically migrate or delete legacy installations, or start or enable either service.

#### Scenario: Existing legacy installation

- **WHEN** an installer runs on a system with a legacy installation
- **THEN** it leaves the legacy binaries, configuration, drivers, state and service definitions untouched

## Reference

| Item                          | Linux                                                        | macOS                                                              |
| ----------------------------- | ------------------------------------------------------------ | ------------------------------------------------------------------ |
| Installer                     | `deploy/systemd/install.sh`                                  | `deploy/launchd/install.sh`                                        |
| Options                       | `--generic-only`, `--idasen`, `--no-omarchy`                 | `[EXECUTABLE [CONFIG [STATE_DIR [OUTPUT]]]]`                       |
| Installs binaries and drivers | yes                                                          | no, copied manually                                                |
| Service definition            | `~/.config/systemd/user/mygeard.service` with an XDG drop-in | `~/Library/LaunchAgents/com.sergey-tihon.mygear.plist`             |
| Logs                          | user journal                                                 | `daemon.stdout.log` and `daemon.stderr.log` in the state directory |

The [README](../../../../README.md) contains installation and service instructions.
