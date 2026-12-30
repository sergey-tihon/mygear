# Spec Delta

## MODIFIED Requirements

### Requirement: Embedded dashboard

The daemon SHALL serve the built MyGear dashboard from its own binary, without Node, external files or a CDN. A missing asset MUST return 404 rather than the index page, and a build without web assets MUST fail.

#### Scenario: Relocated binary

- **WHEN** the binary runs from another directory without the repository
- **THEN** the dashboard loads
