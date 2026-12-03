//! The chip's ADC1, shared by the two things that read it: the noise source
//! for adoption seeds and the battery voltage divider (see
//! [`crate::battery`]). It lives in one owner so the two can never run at
//! the same time.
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
        /// battery divider (`CATODE32_PIN_BATTERY` unset).
        pub fn battery_mv(&mut self) -> Option<u16> {
            #[cfg(battery_adc)]
            {
                self.read_battery_mv()
            }
            #[cfg(not(battery_adc))]
            {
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
            // off again. Put the control register back afterwards so a
            // battery check doesn't leave it drawing current in sleep.
            let ctrl = APB_SARADC::regs().ctrl().read().bits();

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

            // SAFETY: restores the value read above; this function owns ADC1
            // through `&mut self`, so nothing else is using the SAR ADC.
            APB_SARADC::regs().ctrl().write(|w| unsafe { w.bits(ctrl) });

            // The pin sees half the battery voltage.
            ok.then(|| (sum / SAMPLES * 2) as u16)
        }
    }
}

#[cfg(not(feature = "desktop"))]
pub use firmware::Analog;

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
        pub fn battery_mv(&mut self) -> Option<u16> {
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
