# embassy-hcsr04

[![Crates.io](https://img.shields.io/crates/v/embassy-hcsr04.svg)](https://crates.io/crates/embassy-hcsr04)
[![Documentation](https://img.shields.io/docsrs/hazard3-hcsr04/latest.svg)](https://docs.rs/embassy-hcsr04)
[![License](https://img.shields.io/crates/l/hazard3-hcsr04.svg)](LICENSE)

**Async `no_std` driver for the HC-SR04 and HC-SR04P ultrasonic distance sensors.**

Designed for the hazard3 ecosystem, this driver measures distances without blocking the async executor, while providing improved accuracy through temperature compensation.

---

## ⚡ Features

- **Native async**: Uses `hazard3-time` to measure echo duration without blocking busy-waiting.
- **Guaranteed safety**: `#![forbid(unsafe_code)]`, with no dynamic allocation.
- **Temperature compensation**: Includes an adjustable speed-of-sound calculation.
- **Optimized calculations**: Algorithms use integers only (ideal for targets without an FPU).
- **`embedded-hal` compatible**: Works with any GPIO implementing `InputPin` and `OutputPin`.

---

## 📦 Installation

Add this to your `Cargo.toml`:
```toml
[dependencies]
hazard3-hcsr04 = "0.2"
hazard3-time = "0.3"
embedded-hal = "1.0"
```
-------

# 🚀 Usage

**Standard measurement (20°C by default)**

````rust
use hazard3_hcsr04::HcSr04;

// Initialize with TRIG on GP2 and ECHO on GP3
let mut sonar = HcSr04::new(p.PIN_2, p.PIN_3);

loop {
    match sonar.measure_mm().await {
        Ok(dist) => defmt::info!("Distance: {} mm", dist),
        Err(e) => defmt::error!("Error: {:?}", e),
    }
    Timer::after_millis(100).await;
}

````

----

## Accurate measurement with compensation (using a BMP280)

The HC-SR04 is sensitive to ambient temperature. You can pair this driver with embassy-bmp280 for maximum accuracy:

````rust 
let temp = bmp.read().await?.temperature_cdeg; // Get the temperature from the BMP280
let dist = sonar.measure_mm_compensated(temp).await?;

````

----

# 🔴 Wiring (RP2350 example)

| HC-SR04P pin    | Connection   | Note                                       |
| :-------------- | :----------- | :----------------------------------------- |
| **VCC**         | 3.3V         | Use the "P" version for native 3.3V support |
| **GND**         | GND          | Common ground                               |
| **TRIG**        | GP2 (Output) | Trigger signal                              |
| **ECHO**        | GP3 (Input)  | Echo signal                                 |

-----

# 🛠️ Error handling


*The driver returns an `HcSr04Error<E>` enum to identify errors precisely:*

  - `Gpio(E)`: Hardware error on the GPIO pins.

  - `Timeout`: No echo signal received (obstacle too far away or sensor disconnected).

  - `EchoTooLong`: Inconsistent signal (longer than 30ms).



## 🛡️ License

Licensed under either of:

    MIT license (http://opensource.org/licenses/MIT)

    Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0)

at your option.

## 🦅 About

Developed by Jorge Andre Castro.
