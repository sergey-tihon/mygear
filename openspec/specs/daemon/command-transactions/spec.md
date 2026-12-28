# Command transactions Specification

## Purpose

Makes hardware writes serialized, narrowly permitted, confirmed by readback and honest about partial or unknown outcomes.

## Requirements

### Requirement: Serialized endpoint access

A command SHALL hold all of its device's endpoints from the write through the confirming refresh.

#### Scenario: Two relative commands

- **WHEN** two clients each send step +1 at the same time
- **THEN** they run one after the other and both take effect

### Requirement: Confirmed success

A command SHALL succeed only after the affected readable characteristic is observed in the same transaction. For an action, invocation and the following refresh MUST succeed.

#### Scenario: Confirmation read fails

- **WHEN** the write starts but readback fails
- **THEN** the command fails and the value is not inferred from the request

### Requirement: Fresh and permitted writes

Before a DDC write the host SHALL require a fresh read in the transaction and MUST reject changes outside the characteristic's register and bit mask. Unchanged values MUST NOT be written.

#### Scenario: Fresh read fails

- **WHEN** the register cannot be read
- **THEN** nothing is written

#### Scenario: Preserved bits changed

- **WHEN** a driver alters bits outside its mask
- **THEN** the write is refused

#### Scenario: Unchanged value

- **WHEN** the calculated value equals the observed one
- **THEN** no write is sent

### Requirement: Cancellation boundary

Cancellation or a deadline before the first write SHALL prevent the write. After a write starts, its readback MUST complete and its outcome be recorded even if the caller has gone.

#### Scenario: Cancelled while queued

- **WHEN** a request is cancelled before its write is admitted
- **THEN** no write occurs

#### Scenario: Client disconnects mid-write

- **WHEN** the client leaves after the write starts
- **THEN** readback completes and the observation may still be published

### Requirement: No replay or rollback

The host and clients SHALL NOT retry a mutation automatically, and MUST NOT claim rollback after a partial failure or atomicity against monitor menus and other software.

#### Scenario: Multi-write command fails midway

- **WHEN** the second of two writes fails
- **THEN** the command reports failure and later observations show the actual state

### Requirement: Ordered publication

A published snapshot SHALL be complete, validated and atomic. An older observation MUST NOT replace a newer confirmation.

#### Scenario: Delayed timer report

- **WHEN** a timer reading from before a command arrives after its confirmation
- **THEN** the confirmed value is kept
