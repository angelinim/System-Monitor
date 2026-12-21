# system-monitor

A Raspberry Pi Pico with a 128x64 OLED that shows live stats from the host PC:
CPU and GPU usage and temperature, memory, and disk usage. A scrolling graph
shows the history of one metric, and a push button cycles through which metric
is graphed.

Written in Rust as a learning project for embedded development.

## How it works

The project is a Cargo workspace with two programs that talk over USB serial:

- **`host/`**: a normal `std` Rust program on the PC. It collects stats with
  [`sysinfo`](https://crates.io/crates/sysinfo) once a second and sends them to
  the Pico with [`serialport`](https://crates.io/crates/serialport) as one text line:

  ```
  cpu:12.3%,mem:8.4GB,cpu_temp:45.0,disk:61.2%,gpu_usage:5.0%,gpu_temp:40.0
  ```

  It finds the Pico by its USB ID (`c0de:cafe`) and reconnects automatically
  after an unplug.

- **`firmware/`**: `no_std` [Embassy](https://embassy.dev) firmware on the Pico.
  It shows up as a USB CDC ACM (virtual serial) device, parses the incoming
  lines, and draws them with `ssd1306` + `embedded-graphics`. It keeps a
  history per metric for the graph, and shows "Waiting for Host..." or
  "Host not responding" when no data arrives.

## Hardware

| Part | Connection |
|---|---|
| Raspberry Pi Pico (RP2040) | USB to the host PC |
| 0.96" SSD1306 OLED (I2C) | VCC → 3V3(OUT), GND → GND, SDA → GP4, SCL → GP5 |
| Tactile push button | GP15 and GND (internal pull-up) |

## Building and running

A Nix flake provides the dev shell (Rust toolchain, `thumbv6m-none-eabi`
target, `elf2uf2-rs`, `tio`, ...). With direnv it loads on `cd`; otherwise run
`nix develop`.

**Firmware** (run from inside `firmware/`): hold BOOTSEL while plugging in the
Pico, then:

```sh
cd firmware
cargo run --release
```

**Host** (from the workspace root):

```sh
cargo run -p host
```

Or build it with Nix (e.g. to run it as a systemd user service):

```sh
nix build .#host
./result/bin/host
```

Your user needs access to the serial device (on most distros, the `dialout` group).
