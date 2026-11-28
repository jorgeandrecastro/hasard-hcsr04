// Copyright (C) 2026 Jorge Andre Castro

/// Possible errors during an ultrasonic measurement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum HcSr04Error<E> {
    /// Error related to the GPIO pins (Input/Output).
    Gpio(E),
    /// The echo signal was never received (sensor disconnected or out of range).
    Timeout,
    /// The echo lasted too long (> 30ms); the measurement is invalid.
    EchoTooLong,
    /// The sensor did not respond to the trigger pulse.
    SensorNotReady,
}