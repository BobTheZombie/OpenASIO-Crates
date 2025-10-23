# OpenASIO Rust Crates (draft v0.1.0)

This workspace contains:
- `openasio-sys` – raw C ABI bindings and dynamic loader for drivers.
- `openasio` – safe host-side wrapper to load and start a driver.
- `openasio-driver-cpal` – example driver implemented over CPAL (ALSA/JACK).

## Build (Linux)
```bash
sudo apt-get update && sudo apt-get install -y libasound2-dev libjack-jackd2-dev pkg-config
cargo build --workspace
```

## Try the driver in your host (pseudo-code)
```rust
use openasio::{Driver, StreamConfig};

let mut drv = Driver::load(
    "target/debug/libopenasio_driver_cpal.so",
    Box::new(MyHostProcess),
    StreamConfig { sample_rate: 48000, buffer_frames: 256, in_channels: 0, out_channels: 2, interleaved: true }
)?;
drv.open_default()?;
drv.start()?;
// keep drv alive while running audio...
```

> Note: This is a draft API intended for experimentation.
