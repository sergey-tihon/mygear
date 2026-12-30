#[cfg(target_os = "macos")]
use crate::ConnectedPeripheral;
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct BorrowedLink {
    generation: u64,
    service: Uuid,
}

#[derive(PartialEq, Eq)]
enum Link {
    #[cfg(any(target_os = "macos", test))]
    Borrowed(BorrowedLink),
    Owned,
}

#[derive(Default)]
struct LinkOwnership(HashMap<String, Link>);

impl LinkOwnership {
    #[cfg(any(target_os = "macos", test))]
    fn retrieved(&mut self, key: &str, generation: u64, service: Uuid) {
        self.0
            .entry(key.to_owned())
            .or_insert(Link::Borrowed(BorrowedLink {
                generation,
                service,
            }));
    }

    fn borrowed(&self, key: &str) -> Option<BorrowedLink> {
        match self.0.get(key) {
            #[cfg(any(target_os = "macos", test))]
            Some(Link::Borrowed(link)) => Some(*link),
            _ => None,
        }
    }

    fn check_borrow(&self, key: &str, borrowed: Option<BorrowedLink>) -> Result<(), DriverError> {
        if borrowed.is_some() && self.borrowed(key) != borrowed {
            return Err(peripheral_unavailable());
        }
        Ok(())
    }

    fn check_borrowed_attachment(
        &self,
        key: &str,
        borrowed: BorrowedLink,
        still_connected: bool,
    ) -> Result<(), DriverError> {
        if !still_connected {
            return Err(peripheral_unavailable());
        }
        self.check_borrow(key, Some(borrowed))
    }

    fn attached(&mut self, key: &str, borrowed: Option<BorrowedLink>) -> Result<(), DriverError> {
        let validity = self.check_borrow(key, borrowed);
        self.0.insert(key.to_owned(), Link::Owned);
        validity
    }

    fn forget_owned(&mut self, key: &str) {
        if self.0.get(key) == Some(&Link::Owned) {
            self.forget(key);
        }
    }

    fn forget(&mut self, key: &str) {
        self.0.remove(key);
    }

    fn disconnect(
        &mut self,
        key: &str,
        disconnect_native: impl FnOnce() -> BackendFuture<()>,
    ) -> BackendFuture<()> {
        if self.0.remove(key) == Some(Link::Owned) {
            disconnect_native()
        } else {
            Box::pin(async { Ok(()) })
        }
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(super) struct NativeBackend {
    adapter: Rc<RefCell<Option<Adapter>>>,
    peripherals: Rc<RefCell<PeripheralCache<Peripheral>>>,
    characteristics: Rc<RefCell<HashMap<String, Vec<Characteristic>>>>,
    links: Rc<RefCell<LinkOwnership>>,
    events: Rc<RefCell<Option<mpsc::Sender<BackendEvent>>>>,
}

impl NativeBackend {
    pub(super) fn new() -> Result<Self, DriverError> {
        Ok(Self {
            adapter: Rc::new(RefCell::new(None)),
            peripherals: Rc::new(RefCell::new(PeripheralCache::new())),
            characteristics: Rc::new(RefCell::new(HashMap::new())),
            links: Rc::new(RefCell::new(LinkOwnership::default())),
            events: Rc::new(RefCell::new(None)),
        })
    }
}

impl BluetoothBackend for NativeBackend {
    fn start_scan(&mut self, events: mpsc::Sender<BackendEvent>) -> BackendFuture<()> {
        let adapter_slot = self.adapter.clone();
        let peripherals = self.peripherals.clone();
        let event_slot = self.events.clone();
        let links = self.links.clone();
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
                            links.borrow_mut().forget(&id.to_string());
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
                        | CentralEvent::ServicesAdvertisement { id, .. }
                        | CentralEvent::ManufacturerDataAdvertisement { id, .. }
                        | CentralEvent::ServiceDataAdvertisement { id, .. } => {
                            let key = id.to_string();
                            let Ok(peripheral) = adapter.peripheral(&id).await else {
                                continue;
                            };
                            let properties = peripheral.properties().await.ok().flatten();
                            // btleplug also emits DeviceDiscovered for a connected lookup on macOS.
                            #[cfg(target_os = "macos")]
                            if !properties.as_ref().is_some_and(has_advertisement) {
                                continue;
                            }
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
    ) -> BackendFuture<Vec<ConnectedPeripheral>> {
        let filter = filter.clone();
        let adapter = self.adapter.borrow().clone();
        let peripherals = self.peripherals.clone();
        let links = self.links.clone();
        Box::pin(async move {
            let (Some(adapter), Some(service)) = (adapter, filter.connected_service) else {
                return Ok(Vec::new());
            };
            let found = connected_peripherals(&adapter, service).await?;
            let mut staged = Vec::new();
            for peripheral in found {
                let Some(properties) = peripheral.properties().await.ok().flatten() else {
                    continue;
                };
                if !crate::name_matches(&filter, properties.local_name.as_deref()) {
                    continue;
                }
                staged.push((peripheral, properties));
                if staged.len() > crate::MAX_TRACKED {
                    break;
                }
            }

            // A cancelled lookup must not cache handles whose events never reach the owner.
            let mut cache = peripherals.borrow_mut();
            let mut links = links.borrow_mut();
            Ok(staged
                .into_iter()
                .map(|(peripheral, properties)| {
                    let key = peripheral.id().to_string();
                    let sequence = cache.next_sequence();
                    links.retrieved(&key, sequence, service);
                    cache.insert(key.clone(), sequence, peripheral);
                    ConnectedPeripheral {
                        key,
                        name: properties.local_name,
                        sequence,
                    }
                })
                .collect())
        })
    }

    fn forget(&mut self, key: &str, sequence: u64) {
        if self.peripherals.borrow_mut().forget(key, sequence) {
            self.characteristics.borrow_mut().remove(key);
            self.links.borrow_mut().forget(key);
        }
    }

    fn connect(&mut self, key: &str) -> BackendFuture<()> {
        let key = key.to_owned();
        let adapter = self.adapter.borrow().clone();
        let peripheral = self.peripherals.borrow().get(&key).cloned();
        let characteristics = self.characteristics.clone();
        let events = self.events.borrow().clone();
        let links = self.links.clone();
        let Some(peripheral) = peripheral else {
            return Box::pin(async {
                Err(DriverError::new(
                    ErrorCode::DeviceUnavailable,
                    "Bluetooth peripheral is not available.",
                ))
            });
        };
        Box::pin(async move {
            let borrowed = links.borrow().borrowed(&key);
            // CoreBluetooth can report a system-connected peripheral before this client attaches to it.
            let needs_connect = borrowed.is_none()
                || !peripheral
                    .is_connected()
                    .await
                    .map_err(|_| bluetooth_error("Bluetooth connection state is unavailable."))?;
            // Let discovery retry if the link went away while checking its local state.
            links.borrow().check_borrow(&key, borrowed)?;
            if needs_connect {
                if let Some(link) = borrowed {
                    let adapter = adapter.as_ref().ok_or_else(peripheral_unavailable)?;
                    let still_connected = connected_peripherals(adapter, link.service)
                        .await?
                        .iter()
                        .any(|candidate| candidate.id() == peripheral.id());
                    // A local attach is borrowed only if the physical link still exists.
                    links
                        .borrow()
                        .check_borrowed_attachment(&key, link, still_connected)?;
                }
                peripheral
                    .connect()
                    .await
                    .map_err(|_| bluetooth_error("Bluetooth connection failed."))?;
                // A successful connect owns a local attachment, even on a shared system link.
                let attached = links.borrow_mut().attached(&key, borrowed);
                if let Err(error) = attached {
                    if matches!(
                        tokio::time::timeout(
                            std::time::Duration::from_secs(1),
                            peripheral.disconnect()
                        )
                        .await,
                        Ok(Ok(()))
                    ) {
                        links.borrow_mut().forget_owned(&key);
                    }
                    return Err(error);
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
        self.links.borrow_mut().disconnect(key, || {
            let peripheral = self.peripherals.borrow().get(key).cloned();
            Box::pin(async move {
                let Some(peripheral) = peripheral else {
                    return Ok(());
                };
                peripheral
                    .disconnect()
                    .await
                    .map_err(|_| bluetooth_error("Bluetooth connection failed."))
            })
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

#[cfg(any(target_os = "macos", test))]
fn has_advertisement(properties: &btleplug::api::PeripheralProperties) -> bool {
    properties.advertisement_name.is_some()
        || properties.rssi.is_some()
        || !properties.services.is_empty()
        || !properties.manufacturer_data.is_empty()
        || !properties.service_data.is_empty()
}

async fn connected_peripherals(
    adapter: &Adapter,
    service: Uuid,
) -> Result<Vec<Peripheral>, DriverError> {
    adapter
        .retrieve_peripherals(btleplug::api::RetrievePeripheralsOptions {
            services: Some(vec![service]),
            identifiers: None,
        })
        .await
        .map_err(|_| bluetooth_error("Connected Bluetooth lookup failed."))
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
    use super::{
        BackendFuture, BorrowedLink, LinkOwnership, PeripheralCache, Uuid, has_advertisement,
    };
    use btleplug::api::PeripheralProperties;

    const SERVICE: Uuid = Uuid::from_u128(1);

    #[tokio::test]
    async fn disconnect_only_invokes_native_operation_for_the_current_owned_link() {
        let mut links = LinkOwnership::default();
        let mut disconnected = Vec::new();
        let mut native = |key| -> BackendFuture<()> {
            disconnected.push(key);
            Box::pin(async { Ok(()) })
        };

        links.retrieved("borrowed", 1, SERVICE);
        links
            .disconnect("borrowed", || native("borrowed"))
            .await
            .unwrap();

        links.retrieved("reattached", 2, SERVICE);
        let borrowed = links.borrowed("reattached").unwrap();
        assert_eq!(
            borrowed,
            BorrowedLink {
                generation: 2,
                service: SERVICE
            }
        );
        links.retrieved("reattached", 3, SERVICE);
        assert!(
            links
                .check_borrowed_attachment("reattached", borrowed, false)
                .is_err()
        );
        links
            .check_borrowed_attachment("reattached", borrowed, true)
            .unwrap();
        links.attached("reattached", Some(borrowed)).unwrap();
        links
            .disconnect("reattached", || native("reattached"))
            .await
            .unwrap();

        let before_connect = links.borrowed("owned");
        links.retrieved("owned", 4, SERVICE);
        links.attached("owned", before_connect).unwrap();
        links.retrieved("owned", 5, SERVICE);
        links.disconnect("owned", || native("owned")).await.unwrap();
        links
            .disconnect("owned", || native("owned twice"))
            .await
            .unwrap();

        links.retrieved("reconnected", 6, SERVICE);
        let stale_borrow = links.borrowed("reconnected").unwrap();
        links.forget("reconnected");
        assert!(
            links
                .check_borrow("reconnected", Some(stale_borrow))
                .is_err()
        );
        links.retrieved("reconnected", 7, SERVICE);
        assert!(
            links
                .check_borrowed_attachment("reconnected", stale_borrow, true)
                .is_err()
        );
        assert!(links.attached("reconnected", Some(stale_borrow)).is_err());
        links
            .disconnect("reconnected", || native("rollback stale local attachment"))
            .await
            .unwrap();
        links.attached("reconnected", None).unwrap();
        links
            .disconnect("reconnected", || native("reconnected"))
            .await
            .unwrap();

        assert_eq!(
            disconnected,
            [
                "reattached",
                "owned",
                "rollback stale local attachment",
                "reconnected"
            ]
        );
    }

    #[test]
    fn a_retrieved_name_alone_is_not_an_advertisement() {
        let mut properties = PeripheralProperties {
            local_name: Some("Paired name".to_owned()),
            ..Default::default()
        };
        assert!(!has_advertisement(&properties));
        properties.services.push(SERVICE);
        assert!(has_advertisement(&properties));
    }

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
