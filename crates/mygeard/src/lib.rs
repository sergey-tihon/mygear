//! Loopback-only MyGear daemon composition. No built-in devices.
pub mod access;
pub mod config;
pub mod inventory;
pub mod logs;
pub mod server;
#[cfg(feature = "web-ui")]
mod web;

use config::Config;
use mygear_api::ApiError;
use mygear_core::StateStore;
use mygear_ddc::LazyDdc;
use mygear_plugins::{
    CapabilityRegistry, PluginConfig, PluginHost,
    capabilities::{bluetooth::BluetoothCapabilityFactory, ddc::DdcCapabilityFactory},
};
use std::sync::Arc;

/// Register transport metadata now, but create its native owner only on a real
/// enabled package invocation. An empty/disabled package catalog does no DDC I/O.
pub fn start_plugins(
    store: StateStore,
    config: &Config,
) -> Result<(PluginHost, LazyDdc), ApiError> {
    let ddc = LazyDdc::new();
    let mut registry = CapabilityRegistry::default();
    registry.register(Arc::new(DdcCapabilityFactory::with_shared(ddc.clone())))?;
    registry.register(Arc::new(BluetoothCapabilityFactory::lazy_native()))?;
    let host = PluginHost::start(
        store,
        PluginConfig {
            directory: config.plugin_directory.clone(),
            directory_explicit: config.plugin_directory_explicit,
            disabled: config.disabled.clone(),
            discovery_interval_ms: config.discovery_interval_ms,
            settings: config.settings.clone(),
        },
        registry,
    )?;
    Ok((host, ddc))
}
