#![warn(missing_docs)]

//! Device-neutral state and native operation ownership. No hardware policy.
/// Native operation ownership primitives.
pub mod operation;
/// Device-neutral published state storage.
pub mod state;
/// API error type exposed by the core crate.
pub use mygear_api::{ApiError as DriverError, ErrorCode};
/// Native operation authorization, lifecycle, and transport outcome types.
pub use operation::{
    DeviceGrant, EndpointDescriptor, EndpointGates, EndpointToken, GrantLiveness, NativeWork,
    OperationContext, OperationState, TransportOutcome, allocate_endpoint_id,
};
/// Snapshot and cached JSON encoding captured by one publication.
pub use state::PublishedSnapshot;
/// Thread-safe, validated publication of daemon state.
pub use state::StateStore;
