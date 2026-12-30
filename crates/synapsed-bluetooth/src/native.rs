use crate::{BackendEvent, BackendFuture, BluetoothBackend, DriverError, ErrorCode, Uuid};
use btleplug::{
    api::{
        Central, CentralEvent, CharPropFlags, Characteristic, Manager as _, Peripheral as _,
        ScanFilter, WriteType,
    },
    platform::{Adapter, Manager, Peripheral},
};
use futures_util::StreamExt;
use std::{cell::RefCell, collections::HashMap, rc::Rc};
use tokio::sync::mpsc;

/// Peripheral handles tagged with the sequence of their latest queued advertisement.
struct PeripheralCache<T> {
    next_sequence: u64,
    entries: HashMap<String, (u64, T)>,
}

impl<T> PeripheralCache<T> {
    fn new() -> Self {
        Self {
            next_sequence: 0,
            entries: HashMap::new(),
        }
    }

    /// Reserve the sequence for the next advertisement sent to the owner.
    fn next_sequence(&mut self) -> u64 {
        let sequence = self.next_sequence;
        self.next_sequence = self.next_sequence.wrapping_add(1);
        sequence
    }

    fn insert(&mut self, key: String, sequence: u64, value: T) {
        self.entries.insert(key, (sequence, value));
    }

    fn get(&self, key: &str) -> Option<&T> {
        self.entries.get(key).map(|(_, value)| value)
    }

    /// Remove `key` only when `sequence` is still its latest queued advertisement.
    fn forget(&mut self, key: &str, sequence: u64) -> bool {
        if self
            .entries
            .get(key)
            .is_some_and(|(latest, _)| *latest == sequence)
        {
            self.entries.remove(key);
            true
        } else {
            false
        }
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(super) struct NativeBackend {
    adapter: Rc<RefCell<Option<Adapter>>>,
    peripherals: Rc<RefCell<PeripheralCache<Peripheral>>>,
    characteristics: Rc<RefCell<HashMap<String, Vec<Characteristic>>>>,
    owns_link: Rc<RefCell<HashMap<String, bool>>>,
    events: Rc<RefCell<Option<mpsc::Sender<BackendEvent>>>>,
}

impl NativeBackend {
    pub(super) fn new() -> Result<Self, DriverError> {
        Ok(Self {
            adapter: Rc::new(RefCell::new(None)),
            peripherals: Rc::new(RefCell::new(PeripheralCache::new())),
            characteristics: Rc::new(RefCell::new(HashMap::new())),
            owns_link: Rc::new(RefCell::new(HashMap::new())),
            events: Rc::new(RefCell::new(None)),
        })
    }
}

impl BluetoothBackend for NativeBackend {
    fn start_scan(&mut self, events: mpsc::Sender<BackendEvent>) -> BackendFuture<()> {
        let adapter_slot = self.adapter.clone();
        let peripherals = self.peripherals.clone();
        let event_slot = self.events.clone();
        let owns_link = self.owns_link.clone();
        Box::pin(async move {
            let manager = Manager::new()
                .await
                .map_err(|_| bluetooth_error("Bluetooth scan failed."))?;
            let mut adapters = manager
                .adapters()
                .await
                .map_err(|_| bluetooth_error("Bluetooth scan failed."))?;
            let adapter = adapters.drain(..).next().ok_or_else(|| {
                DriverError::new(
                    ErrorCode::DeviceUnavailable,
                    "No Bluetooth adapter is available.",
                )
            })?;
            let mut stream = adapter
                .events()
                .await
                .map_err(|_| bluetooth_error("Bluetooth scan failed."))?;
            adapter
                .start_scan(ScanFilter::default())
                .await
                .map_err(|_| bluetooth_error("Bluetooth scan failed."))?;
            *adapter_slot.borrow_mut() = Some(adapter.clone());
            *event_slot.borrow_mut() = Some(events.clone());
            tokio::task::spawn_local(async move {
                while let Some(event) = stream.next().await {
                    match event {
                        CentralEvent::DeviceDisconnected(id) => {
                            owns_link.borrow_mut().remove(&id.to_string());
                            if events
                                .send(BackendEvent::Disconnected {
                                    key: id.to_string(),
                                })
                                .await
                                .is_err()
                            {
                                break;
                            }
                        }
                        CentralEvent::DeviceDiscovered(id)
                        | CentralEvent::DeviceUpdated(id)
                        | CentralEvent::ServicesAdvertisement { id, .. } => {
                            let key = id.to_string();
                            let Ok(peripheral) = adapter.peripheral(&id).await else {
                                continue;
                            };
                            let properties = peripheral.properties().await.ok().flatten();
                            let name = properties
                                .as_ref()
                                .and_then(|value| value.local_name.clone());
                            let services =
                                properties.map(|value| value.services).unwrap_or_default();
                            let sequence = peripherals.borrow_mut().next_sequence();
                            if events
                                .try_send(BackendEvent::Advertisement {
                                    key: key.clone(),
                                    name,
                                    services,
                                    sequence,
                                })
                                .is_ok()
                            {
                                peripherals.borrow_mut().insert(key, sequence, peripheral);
                            }
                        }
                        _ => {}
                    }
                }
            });
            Ok(())
        })
    }

    #[cfg(target_os = "macos")]
    fn retrieve_connected(
        &mut self,
        filter: &crate::ScanFilter,
    ) -> BackendFuture<Vec<BackendEvent>> {
        let filter = filter.clone();
        let adapter = self.adapter.borrow().clone();
        let peripherals = self.peripherals.clone();
        let owns_link = self.owns_link.clone();
        Box::pin(async move {
            let (Some(adapter), Some(service)) = (adapter, filter.connected_service) else {
                return Ok(Vec::new());
            };
            let found = adapter
                .retrieve_peripherals(btleplug::api::RetrievePeripheralsOptions {
                    services: Some(vec![service]),
                    identifiers: None,
                })
                .await
                .map_err(|_| bluetooth_error("Connected Bluetooth lookup failed."))?;
            let mut events = Vec::new();
            for peripheral in found {
                let Some(properties) = peripheral.properties().await.ok().flatten() else {
                    continue;
                };
                if !crate::name_matches(&filter, properties.local_name.as_deref()) {
                    continue;
                }
                let key = peripheral.id().to_string();
                owns_link.borrow_mut().entry(key.clone()).or_insert(false);
                let mut cache = peripherals.borrow_mut();
                let sequence = cache.next_sequence();
                cache.insert(key.clone(), sequence, peripheral);
                events.push(BackendEvent::Advertisement {
                    key,
                    name: properties.local_name,
                    services: properties.services,
                    sequence,
                });
                if events.len() > crate::MAX_TRACKED {
                    break;
                }
            }
            Ok(events)
        })
    }

    fn forget(&mut self, key: &str, sequence: u64) {
        if self.peripherals.borrow_mut().forget(key, sequence) {
            self.characteristics.borrow_mut().remove(key);
            self.owns_link.borrow_mut().remove(key);
        }
    }

    fn connect(&mut self, key: &str) -> BackendFuture<()> {
        let key = key.to_owned();
        let peripheral = self.peripherals.borrow().get(&key).cloned();
        let characteristics = self.characteristics.clone();
        let events = self.events.borrow().clone();
        let owns_link = self.owns_link.clone();
        let borrowed = owns_link.borrow().get(&key) == Some(&false);
        let Some(peripheral) = peripheral else {
            return Box::pin(async {
                Err(DriverError::new(
                    ErrorCode::DeviceUnavailable,
                    "Bluetooth peripheral is not available.",
                ))
            });
        };
        Box::pin(async move {
            // CoreBluetooth can report a system-connected peripheral before this client attaches to it.
            if !borrowed
                || !peripheral
                    .is_connected()
                    .await
                    .map_err(|_| bluetooth_error("Bluetooth connection state is unavailable."))?
            {
                peripheral
                    .connect()
                    .await
                    .map_err(|_| bluetooth_error("Bluetooth connection failed."))?;
                if !borrowed {
                    owns_link.borrow_mut().insert(key.clone(), true);
                }
            }
            peripheral
                .discover_services()
                .await
                .map_err(|_| bluetooth_error("Bluetooth connection failed."))?;
            characteristics.borrow_mut().insert(
                key.clone(),
                peripheral.characteristics().into_iter().collect(),
            );
            let mut notifications = peripheral
                .notifications()
                .await
                .map_err(|_| bluetooth_error("Bluetooth connection failed."))?;
            if let Some(events) = events {
                let notification_key = key;
                tokio::task::spawn_local(async move {
                    while let Some(notification) = notifications.next().await {
                        let _ = events.try_send(BackendEvent::Notification {
                            key: notification_key.clone(),
                            characteristic: notification.uuid,
                            bytes: notification.value,
                        });
                    }
                });
            }
            Ok(())
        })
    }

    fn disconnect(&mut self, key: &str) -> BackendFuture<()> {
        let peripheral = (self.owns_link.borrow_mut().remove(key) == Some(true))
            .then(|| self.peripherals.borrow().get(key).cloned())
            .flatten();
        Box::pin(async move {
            let Some(peripheral) = peripheral else {
                return Ok(());
            };
            peripheral
                .disconnect()
                .await
                .map_err(|_| bluetooth_error("Bluetooth connection failed."))
        })
    }

    fn read(&mut self, key: &str, characteristic: Uuid) -> BackendFuture<Vec<u8>> {
        let peripheral = self.peripherals.borrow().get(key).cloned();
        let characteristic = lookup(&self.characteristics, key, characteristic);
        Box::pin(async move {
            let peripheral = peripheral.ok_or_else(peripheral_unavailable)?;
            let characteristic = characteristic?;
            peripheral
                .read(&characteristic)
                .await
                .map_err(|_| bluetooth_error("Bluetooth read failed."))
        })
    }

    fn write(&mut self, key: &str, uuid: Uuid, bytes: Vec<u8>) -> BackendFuture<()> {
        let peripheral = self.peripherals.borrow().get(key).cloned();
        let characteristic = lookup(&self.characteristics, key, uuid);
        Box::pin(async move {
            let peripheral = peripheral.ok_or_else(peripheral_unavailable)?;
            let characteristic = characteristic?;
            let write_type = if characteristic.properties.contains(CharPropFlags::WRITE) {
                WriteType::WithResponse
            } else if characteristic
                .properties
                .contains(CharPropFlags::WRITE_WITHOUT_RESPONSE)
            {
                WriteType::WithoutResponse
            } else {
                return Err(DriverError::new(
                    ErrorCode::UnsupportedOperation,
                    "Bluetooth characteristic does not support writes.",
                ));
            };
            peripheral
                .write(&characteristic, &bytes, write_type)
                .await
                .map_err(|_| bluetooth_error("Bluetooth write failed."))
        })
    }

    fn subscribe(&mut self, key: &str, uuid: Uuid) -> BackendFuture<()> {
        let peripheral = self.peripherals.borrow().get(key).cloned();
        let characteristic = lookup(&self.characteristics, key, uuid);
        Box::pin(async move {
            let peripheral = peripheral.ok_or_else(peripheral_unavailable)?;
            let characteristic = characteristic?;
            peripheral
                .subscribe(&characteristic)
                .await
                .map_err(|_| bluetooth_error("Bluetooth notification setup failed."))
        })
    }
}

fn lookup(
    cache: &Rc<RefCell<HashMap<String, Vec<Characteristic>>>>,
    key: &str,
    uuid: Uuid,
) -> Result<Characteristic, DriverError> {
    let matches: Vec<_> = cache
        .borrow()
        .get(key)
        .into_iter()
        .flatten()
        .filter(|characteristic| characteristic.uuid == uuid)
        .cloned()
        .collect();
    match matches.len() {
        0 => Err(DriverError::new(
            ErrorCode::UnsupportedOperation,
            "Bluetooth characteristic is not available on this peripheral.",
        )),
        1 => Ok(matches[0].clone()),
        _ => Err(bluetooth_error(
            "Bluetooth characteristic UUID is ambiguous on this peripheral.",
        )),
    }
}

fn peripheral_unavailable() -> DriverError {
    DriverError::new(
        ErrorCode::DeviceUnavailable,
        "Bluetooth peripheral is not available.",
    )
}

fn bluetooth_error(message: &'static str) -> DriverError {
    DriverError::new(ErrorCode::BluetoothError, message)
}

#[cfg(test)]
mod tests {
    use super::PeripheralCache;

    #[test]
    fn forget_keeps_an_entry_replaced_by_a_newer_advertisement() {
        let mut cache = PeripheralCache::new();
        let first = cache.next_sequence();
        cache.insert("desk".to_owned(), first, "old");

        let second = cache.next_sequence();
        cache.insert("desk".to_owned(), second, "new");

        assert!(!cache.forget("desk", first));
        assert_eq!(cache.get("desk"), Some(&"new"));
        assert!(cache.forget("desk", second));
        assert_eq!(cache.get("desk"), None);
    }
}
