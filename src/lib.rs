// Copyright (C) 2026 Jorge Andre Castro

//! # hazard3-hcsr04
//!
//! Async `no_std` driver for the HC-SR04 / HC-SR04P ultrasonic distance sensor.
//!
//! ## Minimal example
//! ```rust,ignore
//! let mut sonar = HcSr04::new(p.PIN_TRIG, p.PIN_ECHO);
//! let dist = sonar.measure_mm().await?; 
//! ```

#![no_std]
#![forbid(unsafe_code)]

pub mod error;
pub use error::HcSr04Error;

use hazard3_time::{Duration, Instant, Timer};
use embedded_hal::digital::{InputPin, OutputPin};

/// Driver for the HC-SR04P.
pub struct HcSr04<TRIG, ECHO> {
    trig: TRIG,
    echo: ECHO,
}

impl<TRIG, ECHO, E> HcSr04<TRIG, ECHO>
where
    TRIG: OutputPin<Error = E>,
    ECHO: InputPin<Error = E>,
{
    /// Creates a new driver instance.
    pub fn new(mut trig: TRIG, echo: ECHO) -> Self {
        let _ = trig.set_low();
        Self { trig, echo }
    }

    /// Measures the distance in millimeters (speed of sound at 20°C).
    pub async fn measure_mm(&mut self) -> Result<u32, HcSr04Error<E>> {
        self.measure_mm_compensated(2000).await // 20.00°C by default
    }

    /// Measures the distance in mm with temperature compensation.
    ///
    /// `temp_cdeg`: temperature in hundredths of a degree (e.g. `bmp.read().await?.temperature_cdeg`).
    pub async fn measure_mm_compensated(&mut self, temp_cdeg: i32) -> Result<u32, HcSr04Error<E>> {
        // 1. 10µs trigger pulse
        self.trig.set_high().map_err(HcSr04Error::Gpio)?;
        Timer::after_micros(10).await;
        self.trig.set_low().map_err(HcSr04Error::Gpio)?;

        // 2. Wait for the Echo rising edge (5ms timeout)
        let mut retry = 0;
        while self.echo.is_low().map_err(HcSr04Error::Gpio)? {
            Timer::after_micros(10).await;
            retry += 1;
            if retry > 500 {
                return Err(HcSr04Error::Timeout);
            }
        }

        let start = Instant::now();

        // 3. Wait for the Echo falling edge (max 30ms for ~5m)
        while self.echo.is_high().map_err(HcSr04Error::Gpio)? {
            if start.elapsed() > Duration::from_millis(30) {
                return Err(HcSr04Error::EchoTooLong);
            }
            // Yield to let the executor run other tasks.
            Timer::after_micros(20).await;
        }

        let duration_us = start.elapsed().as_micros() as u32;

        // 4. Calculate the speed of sound (v ≈ 331.3 + 0.606 * T)
        // Calculate speed in (mm/s) * 1024 to preserve precision using integers.
        // 331300 mm/s at 0°C. 606 mm/s per degree.
        let speed_mm_s = 331300 + (606 * temp_cdeg) / 100;
        
        // Distance = (time_s * speed) / 2
        // distance_mm = (duration_us / 1_000_000 * speed_mm_s) / 2
        let distance_mm = ((duration_us as u64 * speed_mm_s as u64) / 2_000_000) as u32;

        Ok(distance_mm)
    }
}