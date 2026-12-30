# Spec Delta

## MODIFIED Requirements

### Requirement: Endpoint configuration

The CLI SHALL use `--endpoint`, then `MYGEAR_ENDPOINT`, then `client.toml`, then the default. Stream Deck and tray skip the flag, the web uses its page origin and Omarchy uses its widget setting. The default client file is `$XDG_CONFIG_HOME/mygear/client.toml` or `~/.config/mygear/client.toml`; it MUST contain only `endpoint`.

#### Scenario: Token in client file

- **WHEN** `client.toml` contains another field
- **THEN** the client reports a configuration error
