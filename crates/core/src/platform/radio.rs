//! Wi-Fi radio handles: the `esp_hal::peripherals::WIFI` marker and the
//! `esp_radio::wifi` controller. Only boards with the `wifi` capability
//! have them; everything that uses them is compiled out elsewhere.

pub use esp_hal::peripherals::WIFI;
pub use esp_radio::wifi::WifiController;
