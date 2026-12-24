use serde::Serialize;

use crate::{Error, command::routes};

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
#[derive(Clone, Copy, Default)]
pub struct WifiOptions<'a> {
    /// SSID to connect to when enabling Wi-Fi.
    pub ssid: Option<&'a str>,
    /// Password used with the SSID.
    pub password: Option<&'a str>,
}

impl Device<'_, '_> {
    /// Queries whether the selected network feature is enabled.
    pub fn query_network(&self, network_type: NetworkType) -> Result<bool, Error> {
        self.0.execute(routes::query_network(network_type))
    }

    /// Sets a network feature's state. Wi-Fi connection settings are optional
    /// and apply when enabling Wi-Fi.
    pub fn set_network(
        &self,
        network_type: NetworkType,
        enabled: bool,
        wifi: Option<WifiOptions<'_>>,
    ) -> Result<bool, Error> {
        self.0.execute(routes::set_network(
            network_type,
            enabled,
            wifi.unwrap_or_default(),
        ))
    }
}
