//! The chip's ADC1, shared by the two things that read it: the noise source
//! for adoption seeds and the battery voltage divider (see
//! [`crate::battery`]). It lives in one owner so the two can never run at
//! the same time. Neither uses the ADC while the radio is on: on the C6 and
//! H2 the radio's PHY shares the SAR ADC hardware.
//!
//! On desktop there is no ADC: entropy comes from the OS-seeded [`Rng`], and
//! the battery reads a fixed, plausible voltage so the readout can be seen
//! in the simulator.

#[cfg(not(feature = "desktop"))]
mod firmware {
    use esp_hal::{
        delay::Delay,
        peripherals::{ADC1, RNG},
        rng::{Rng, TrngSource},
    };

    /// Gap before each sample, so new ADC noise reaches the RNG between reads.
    const SAMPLE_GAP_US: u32 = 100;

    pub struct Analog {
        rng: RNG<'static>,
        adc: ADC1<'static>,
        #[cfg(battery_adc)]
        battery: crate::board::config::BatteryPin,
    }

    impl Analog {
        pub fn new(
            rng: RNG<'static>,
            adc: ADC1<'static>,
            #[cfg(battery_adc)] battery: crate::board::config::BatteryPin,
        ) -> Self {
            Self {
                rng,
                adc,
                #[cfg(battery_adc)]
                battery,
            }
        }

        /// Fill `out` with RNG words drawn while a physical noise source runs.
        ///
        /// With the radio up, RF already feeds the RNG, and tearing down
        /// `TrngSource` would rewrite analog registers under the live PHY, so
        /// the ADC source is only used while the radio is off.
        pub fn collect_entropy(&mut self, rng: &Rng, radio_on: bool, out: &mut [u32]) {
            let _source = if radio_on {
                None
            } else {
                Some(TrngSource::new(self.rng.reborrow(), self.adc.reborrow()))
            };
            let delay = Delay::new();
            for slot in out.iter_mut() {
                delay.delay_micros(SAMPLE_GAP_US);
                *slot = rng.random();
            }
        }

        /// The battery voltage in millivolts, or `None` when the board has no
        /// battery divider (`CATODE32_PIN_BATTERY` unset) or the radio is on.
        pub fn battery_mv(&mut self, radio_on: bool) -> Option<u16> {
            #[cfg(battery_adc)]
            {
                if radio_on {
                    return None;
                }
                self.read_battery_mv()
            }
            #[cfg(not(battery_adc))]
            {
                let _ = radio_on;
                None
            }
        }

        #[cfg(battery_adc)]
        fn read_battery_mv(&mut self) -> Option<u16> {
            use esp_hal::{
                analog::adc::{Adc, AdcCalCurve, AdcConfig, Attenuation},
                peripherals::APB_SARADC,
            };

            /// Averaged per reading, to smooth out noise from the radio and
            /// the display.
            const SAMPLES: u32 = 16;
            /// A conversion takes a few microseconds; this many polls means
            /// the ADC has stopped answering.
            const MAX_POLLS: u32 = 10_000;

            // `Adc::new` forces the SAR ADC powered on and nothing turns it
            // off again. Put those fields back afterwards so a battery check
            // doesn't leave it drawing current in sleep.
            let before = APB_SARADC::regs().ctrl().read();
            let (start_force, start, clk_gated, xpd) = (
                before.start_force().bit(),
                before.start().bit(),
                before.sar_clk_gated().bit(),
                before.xpd_sar_force().bits(),
            );
            // The S3's driver also forces the SAR on through the RTC-side
            // `SENS` registers.
            #[cfg(feature = "s3")]
            let sens_before = {
                let sens = esp_hal::peripherals::SENS::regs();
                let power = sens.sar_power_xpd_sar().read();
                (
                    power.force_xpd_sar().bits(),
                    power.sarclk_en().bit(),
                    sens.sar_peri_clk_gate_conf().read().saradc_clk_en().bit(),
                    sens.sar_meas1_ctrl1().read().force_xpd_amp().bits(),
                )
            };

            let mut config = AdcConfig::new();
            // 11 dB attenuation covers about 0-3.1 V at the pin, so 0-6.2 V
            // of battery through the 1:2 divider. The curve calibration uses
            // the chip's factory eFuse values and returns millivolts.
            let mut pin = config.enable_pin_with_cal::<_, AdcCalCurve<ADC1<'_>>>(
                self.battery.reborrow(),
                Attenuation::_11dB,
            );
            let mut adc = Adc::new(self.adc.reborrow(), config);

            let mut sum = 0u32;
            let mut ok = true;
            'samples: for _ in 0..SAMPLES {
                for _ in 0..MAX_POLLS {
                    if let Ok(mv) = adc.read_oneshot(&mut pin) {
                        sum += u32::from(mv);
                        continue 'samples;
                    }
                }
                ok = false;
                break;
            }
            drop(adc);

            // SAFETY: restores field values read above; this function owns
            // ADC1 through `&mut self`, so nothing else is using the SAR ADC.
            APB_SARADC::regs().ctrl().modify(|_, w| unsafe {
                w.start_force().bit(start_force);
                w.start().bit(start);
                w.sar_clk_gated().bit(clk_gated);
                w.xpd_sar_force().bits(xpd)
            });
            #[cfg(feature = "s3")]
            {
                let (force_xpd_sar, sarclk_en, saradc_clk_en, force_xpd_amp) = sens_before;
                let sens = esp_hal::peripherals::SENS::regs();
                // SAFETY: as above, restores values read before the read.
                sens.sar_power_xpd_sar().modify(|_, w| unsafe {
                    w.force_xpd_sar().bits(force_xpd_sar);
                    w.sarclk_en().bit(sarclk_en)
                });
                sens.sar_peri_clk_gate_conf()
                    .modify(|_, w| w.saradc_clk_en().bit(saradc_clk_en));
                sens.sar_meas1_ctrl1()
                    .modify(|_, w| unsafe { w.force_xpd_amp().bits(force_xpd_amp) });
            }

            // The pin sees half the battery voltage.
            ok.then(|| (sum / SAMPLES * 2) as u16)
        }
    }

    /// Hand the SAR ADC's power control back from the radio. Call once the
    /// radio (Wi-Fi or BLE) is fully shut down.
    ///
    /// On the C6 and H2 the radio's PHY library sets `saradc2_pwdet_drv`
    /// while it runs. That bit makes the SAR's power follow the PHY's
    /// power-detector config instead of the ADC's own `xpd_sar_force`, which
    /// esp-hal's ADC driver uses. ESP-IDF's ADC driver forces power on
    /// through the power-detector config around every read; esp-hal's
    /// doesn't, and esp-radio/esp-phy never clear the bit when the PHY shuts
    /// down. So after the first radio session every ADC read is unpowered
    /// and returns full scale (4095) until reboot: the battery reads about
    /// 8 V and adoption noise comes from a dead ADC. Clearing the bit puts
    /// the SAR back in its boot state.
    pub fn release_adc_from_radio() {
        #[cfg(any(feature = "c6", feature = "h2"))]
        esp_hal::peripherals::APB_SARADC::regs()
            .ctrl()
            .modify(|_, w| w.saradc2_pwdet_drv().clear_bit());
    }
}

#[cfg(not(feature = "desktop"))]
pub use firmware::{release_adc_from_radio, Analog};

#[cfg(feature = "desktop")]
mod desktop {
    use crate::platform::rng::Rng;

    /// Same surface as the firmware type; the desktop `Rng` is already
    /// OS-seeded, so there is no peripheral to switch on.
    pub struct Analog;

    impl Analog {
        pub fn new() -> Self {
            Self
        }

        pub fn collect_entropy(&mut self, rng: &Rng, _radio_on: bool, out: &mut [u32]) {
            for slot in out.iter_mut() {
                *slot = rng.random();
            }
        }

        /// A partly charged battery, so the simulator shows the readout.
        pub fn battery_mv(&mut self, _radio_on: bool) -> Option<u16> {
            Some(3900)
        }
    }

    impl Default for Analog {
        fn default() -> Self {
            Self::new()
        }
    }
}

#[cfg(feature = "desktop")]
pub use desktop::Analog;
