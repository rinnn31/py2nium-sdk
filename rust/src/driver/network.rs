use std::fmt;

use serde::Serialize;

use crate::Error;

use super::Device;

/// Network features supported by the device endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NetworkType {
    /// Wi-Fi.
    Wifi,
    /// Mobile data.
    MobileData,
    /// Airplane mode.
    Airplane,
}

/// Optional connection settings for enabling Wi-Fi.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct WifiOptions<'a> {
    /// SSID to connect to when enabling Wi-Fi.
    pub ssid: Option<&'a str>,
    /// Password used with the SSID.
    pub password: Option<&'a str>,
}

impl fmt::Debug for WifiOptions<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WifiOptions")
            .field("ssid", &self.ssid)
            .field("password", &self.password.map(|_| "<redacted>"))
            .finish()
    }
}

impl Device<'_, '_> {
    /// Queries whether the selected network feature is enabled.
    pub fn query_network(&self, network_type: NetworkType) -> Result<bool, Error> {
        self.0.execute(endpoint::query_network(network_type))
    }

    /// Sets a network feature's state. Wi-Fi connection settings are optional
    /// and apply when enabling Wi-Fi.
    pub fn set_network(
        &self,
        network_type: NetworkType,
        enabled: bool,
        wifi: Option<WifiOptions<'_>>,
    ) -> Result<bool, Error> {
        self.0.execute(endpoint::set_network(
            network_type,
            enabled,
            wifi.unwrap_or_default(),
        ))
    }
}

mod endpoint {
    use super::{NetworkType, WifiOptions};
    use crate::command::routes::{NETWORK, Request, required, with_optional};
    use serde_json::{Value, json};

    pub(super) fn query_network(network_type: NetworkType) -> Request<bool> {
        required(
            NETWORK,
            Some(json!({"networkType": network_type, "action": "query"})),
        )
    }

    pub(super) fn set_network(
        network_type: NetworkType,
        enabled: bool,
        wifi: WifiOptions<'_>,
    ) -> Request<bool> {
        let body = with_optional(
            json!({"networkType": network_type, "action": "set", "enabled": enabled}),
            [
                ("wifiSsid", wifi.ssid.map(Value::from)),
                ("wifiPassword", wifi.password.map(Value::from)),
            ],
        );
        required(NETWORK, Some(body))
    }
}
