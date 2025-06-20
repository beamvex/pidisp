# Raspberry Pi MHS35 TFT Display Controller

This Rust project provides a driver and control interface for the MHS35 TFT display on a Raspberry Pi 3B+ using GPIO pins.

## Hardware Requirements

- Raspberry Pi 3B+
- MHS35 TFT Display (3.5-inch)
- Appropriate GPIO connections

## Pin Connections

The MHS35 TFT display uses the following GPIO pins:

- SPI0: MOSI (GPIO10), MISO (GPIO9), SCLK (GPIO11)
- CS: GPIO8
- DC (Data/Command): GPIO24
- RST (Reset): GPIO25
- Backlight: GPIO18

## Building

Make sure you have Rust installed on your Raspberry Pi:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Then build the project:

```bash
cargo build --release
```

## Running

```bash
sudo ./target/release/pidisp
```

Note: Root privileges are required for GPIO access.

## Features

- Hardware SPI communication
- Display initialization and configuration
- Basic graphics primitives support
- Backlight control
- Error handling and logging

## License

MIT License
