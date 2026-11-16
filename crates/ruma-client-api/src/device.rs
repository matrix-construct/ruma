//! Endpoints for managing devices.

use ruma_common::{MilliSecondsSinceUnixEpoch, OwnedDeviceId};
use serde::{Deserialize, Serialize};
use smallstr::SmallString;

pub mod delete_device;
pub mod delete_devices;
pub mod get_device;
pub mod get_devices;
pub mod update_device;

/// Inline-byte buffer for a device's display name.
pub type DisplayName = SmallString<[u8; 40]>;

/// Inline-byte buffer for a session's last-seen IP address (IPv4 or IPv6).
pub type LastSeenIp = SmallString<[u8; 48]>;

/// Information about a registered device.
#[derive(Clone, Debug, Deserialize, Hash, Serialize)]
#[cfg_attr(not(ruma_unstable_exhaustive_types), non_exhaustive)]
pub struct Device {
    /// Device ID
    pub device_id: OwnedDeviceId,

    /// Public display name of the device.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<DisplayName>,

    /// Most recently seen IP address of the session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_seen_ip: Option<LastSeenIp>,

    /// Unix timestamp that the session was last active.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_seen_ts: Option<MilliSecondsSinceUnixEpoch>,
}

impl Device {
    /// Creates a new `Device` with the given device ID.
    pub fn new(device_id: OwnedDeviceId) -> Self {
        Self { device_id, display_name: None, last_seen_ip: None, last_seen_ts: None }
    }
}
