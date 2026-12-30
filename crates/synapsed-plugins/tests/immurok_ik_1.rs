use std::{
    collections::BTreeMap,
    fs,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use synapsed_api::{
    Characteristic, CharacteristicAccess, CharacteristicCommand, CharacteristicSpec,
    CharacteristicStatus, CharacteristicValue, DriverState, ErrorCode, NodeInfo, Snapshot,
};
use synapsed_bluetooth::{
    BluetoothClient, Uuid,
    test_support::{FakeBackend, FakePeripheral, FakeState, FakeStateHandle, drop_link},
};
use synapsed_core::StateStore;
use synapsed_plugins::{
    CapabilityRegistry, PluginConfig, PluginHost,
    capabilities::bluetooth::BluetoothCapabilityFactory,
};
use tempfile::TempDir;
use tokio::sync::Semaphore;

const ID: &str = "immurok-ik-1";
const NAME: &str = "immurok IK-1";
const BATTERY: Uuid = Uuid::from_u128(0x00002a1900001000800000805f9b34fb);
const SERVICE: Uuid = Uuid::from_u128(0x0000180f00001000800000805f9b34fb);
const KEY: &str = "ik-1-a";

fn start(
    names: &[(&str, &str)],
    settings: BTreeMap<String, serde_json::Value>,
    gate: Option<Arc<Semaphore>>,
    connected_only: bool,
) -> (TempDir, PluginHost, StateStore, FakeStateHandle) {
    let packages = tempfile::tempdir().unwrap();
    let directory = packages.path().join(ID);
    fs::create_dir(&directory).unwrap();
    fs::write(
        directory.join("plugin.json"),
        include_str!("../../../drivers/immurok-ik-1/plugin.json"),
    )
    .unwrap();
    let source = include_str!("../../../drivers/immurok-ik-1/driver.lua");
    // Keep the production poll interval without making the fixture wait a minute per sample.
    let (before, after) = source.split_once("pollIntervalMs = 60000").unwrap();
    fs::write(
        directory.join("driver.lua"),
        format!("{before}pollIntervalMs = 500{after}"),
    )
    .unwrap();

    let state = Arc::new(Mutex::new(FakeState {
        peripherals: names
            .iter()
            .map(|(key, name)| FakePeripheral {
                key: (*key).into(),
                name: Some((*name).into()),
                services: vec![SERVICE],
                values: Default::default(),
            })
            .collect(),
        connect_gate: gate,
        connected_only: names
            .iter()
            .filter(|_| connected_only)
            .map(|(key, _)| (*key).into())
            .collect(),
        ..FakeState::default()
    }));
    let backend_state = state.clone();
    let client =
        BluetoothClient::start_with_backend(move || Ok(FakeBackend::new(backend_state))).unwrap();
    let mut registry = CapabilityRegistry::default();
    registry
        .register(Arc::new(BluetoothCapabilityFactory::new(client)))
        .unwrap();
    let store = StateStore::new(NodeInfo {
        node_id: "00000000-0000-4000-8000-000000000001".into(),
        instance_id: "00000000-0000-4000-8000-000000000002".into(),
        name: "IK-1 fixture".into(),
    })
    .unwrap();
    let host = PluginHost::start(
        store.clone(),
        PluginConfig {
            directory: packages.path().into(),
            directory_explicit: true,
            disabled: vec![],
            discovery_interval_ms: 1000,
            settings,
        },
        registry,
    )
    .unwrap();
    (packages, host, store, state)
}

async fn until(store: &StateStore, predicate: impl Fn(&Snapshot) -> bool) -> Arc<Snapshot> {
    let mut changed = store.subscribe();
    tokio::time::timeout(Duration::from_secs(8), async {
        loop {
            let snapshot = changed.borrow_and_update().snapshot().clone();
            if predicate(&snapshot) {
                return snapshot;
            }
            changed.changed().await.unwrap();
        }
    })
    .await
    .unwrap_or_else(|_| panic!("expected IK-1 state transition: {:#?}", store.snapshot()))
}

async fn shutdown(host: PluginHost, state: &FakeStateHandle) {
    host.shutdown(Instant::now() + Duration::from_secs(5))
        .await
        .unwrap();
    let state = state.lock().unwrap();
    assert!(state.writes.is_empty());
    assert_eq!(state.subscriptions, 0);
}

fn battery(snapshot: &Snapshot) -> Option<&Characteristic> {
    snapshot.devices.first()?.characteristics.first()
}

async fn reading(
    store: &StateStore,
    status: CharacteristicStatus,
    level: Option<f64>,
) -> Arc<Snapshot> {
    let value = level.map(CharacteristicValue::Number);
    until(store, |snapshot| {
        battery(snapshot).is_some_and(|battery| battery.status == status && battery.value == value)
    })
    .await
}

fn sample(state: &FakeStateHandle, bytes: Option<&[u8]>) {
    let mut state = state.lock().unwrap();
    let values = &mut state.peripherals[0].values;
    if let Some(bytes) = bytes {
        values.insert(BATTERY, bytes.to_vec());
    } else {
        values.remove(&BATTERY);
    }
}

#[tokio::test]
async fn refuses_unrelated_names_ambiguity_and_settings_before_connecting() {
    for (names, settings, driver_state, code) in [
        (
            vec![
                (KEY, "Some other authenticator"),
                ("other", "immurok IK-10"),
            ],
            BTreeMap::new(),
            DriverState::Online,
            None,
        ),
        (
            vec![(KEY, NAME), ("other", NAME)],
            BTreeMap::new(),
            DriverState::Ambiguous,
            Some(ErrorCode::AmbiguousDevice),
        ),
        (
            vec![(KEY, NAME)],
            BTreeMap::from([(ID.to_owned(), serde_json::json!({"name": NAME}))]),
            DriverState::Error,
            Some(ErrorCode::PluginError),
        ),
    ] {
        let (_packages, host, store, state) = start(&names, settings, None, true);
        let snapshot = until(&store, |snapshot| {
            snapshot
                .drivers
                .iter()
                .any(|driver| driver.state == driver_state)
        })
        .await;
        assert_eq!(
            snapshot.drivers[0].error.as_ref().map(|error| error.code),
            code
        );
        assert!(snapshot.devices.is_empty());
        shutdown(host, &state).await;
        assert_eq!(state.lock().unwrap().connects, 0);
    }
}

#[tokio::test]
async fn polls_battery_only_and_retains_stale_values_across_failures() {
    let gate = Arc::new(Semaphore::new(0));
    let (_packages, host, store, state) =
        start(&[(KEY, NAME)], BTreeMap::new(), Some(gate.clone()), true);
    let pending = until(&store, |snapshot| {
        snapshot.drivers.iter().any(|driver| {
            driver
                .error
                .as_ref()
                .is_some_and(|error| error.code == ErrorCode::DeviceUnavailable)
        })
    })
    .await;
    assert!(pending.devices.is_empty());
    gate.add_permits(1);
    reading(&store, CharacteristicStatus::Error, None).await;

    sample(&state, Some(&[0]));
    let snapshot = reading(&store, CharacteristicStatus::Ok, Some(0.0)).await;
    assert_eq!(snapshot.devices.len(), 1);
    assert_eq!(snapshot.devices[0].id, ID);
    assert_eq!(snapshot.devices[0].characteristics.len(), 1);
    let battery = battery(&snapshot).unwrap();
    assert_eq!(battery.id, "battery");
    assert_eq!(
        battery.access,
        CharacteristicAccess {
            read: true,
            write: false,
            notify: false
        }
    );
    assert_eq!(
        battery.spec,
        CharacteristicSpec::Number {
            minimum: Some(0.0),
            maximum: Some(100.0),
            step: None,
            integer: true,
            unit: Some("%".into())
        }
    );
    let error = host
        .dispatch(
            ID,
            "battery",
            CharacteristicCommand::Set {
                value: CharacteristicValue::Number(50.0),
            },
        )
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::UnsupportedOperation);

    for bad in [Some(&[101][..]), Some(&[][..]), Some(&[42, 0][..]), None] {
        sample(&state, Some(&[100]));
        reading(&store, CharacteristicStatus::Ok, Some(100.0)).await;
        sample(&state, bad);
        reading(&store, CharacteristicStatus::Error, Some(100.0)).await;
    }

    drop_link(&state, KEY);
    reading(&store, CharacteristicStatus::Unavailable, Some(100.0)).await;
    sample(&state, Some(&[50]));
    gate.add_permits(1);
    reading(&store, CharacteristicStatus::Ok, Some(50.0)).await;
    shutdown(host, &state).await;
    assert_eq!(state.lock().unwrap().connects, 2);
}
