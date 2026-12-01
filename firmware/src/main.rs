#![no_std]
#![no_main]

mod display;
mod layout;
mod graph;
mod diagnostics;
mod history;

use display::{ draw_message_at_point, clear_screen, flush_screen};
use graph::draw_graph;
use diagnostics::{DiagnosticType, DiagnosticLabelInfo};
use history::{init_history, set_history };

use core::fmt::Write;
use embassy_executor::Spawner;
use embassy_rp::bind_interrupts;
use embassy_rp::i2c::{self, I2c};
use embassy_rp::peripherals::USB;
use embassy_rp::usb::{Driver, InterruptHandler};
use embassy_time::{Duration, TimeoutError, with_timeout};
use embassy_usb::UsbDevice;
use embassy_usb::class::cdc_acm::{CdcAcmClass, State};
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::mono_font::ascii::FONT_6X10;
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;
use heapless::{String, Vec};
use panic_halt as _;
use ssd1306::prelude::*;
use ssd1306::{I2CDisplayInterface, Ssd1306};
use static_cell::StaticCell;


bind_interrupts!(struct Irqs {
   USBCTRL_IRQ => InterruptHandler<USB>;
});

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_rp::init(Default::default());
    let driver = Driver::new(p.USB, Irqs);

    let config = {
        let mut config = embassy_usb::Config::new(0xc0de, 0xcafe);
        config.manufacturer = Some("Ginko");
        config.product = Some("USB-serial Test");
        config.serial_number = Some("00000000");
        config.max_power = 100;
        config.max_packet_size_0 = 64;
        config
    };

    let mut builder = {
        static CONFIG_DESCRIPTOR: StaticCell<[u8; 256]> = StaticCell::new();
        static BOS_DESCRIPTOR: StaticCell<[u8; 256]> = StaticCell::new();
        static CONTROL_BUF: StaticCell<[u8; 64]> = StaticCell::new();

        let builder = embassy_usb::Builder::new(
            driver,
            config,
            CONFIG_DESCRIPTOR.init([0; 256]),
            BOS_DESCRIPTOR.init([0; 256]),
            &mut [],
            CONTROL_BUF.init([0; 64]),
        );
        builder
    };

    let mut class = {
        static STATE: StaticCell<State> = StaticCell::new();
        let state = STATE.init(State::new());
        CdcAcmClass::new(&mut builder, state, 64)
    };

    let usb = builder.build();

    spawner.spawn(usb_task(usb).unwrap());

    let sda = p.PIN_4;
    let scl = p.PIN_5;

    let i2c = I2c::new_blocking(p.I2C0, scl, sda, i2c::Config::default());
    let interface = I2CDisplayInterface::new(i2c);
    let mut display = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();
    display.init().unwrap();
    let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);

    draw_message_at_point(style, &mut display, Point::new(0, 0), "Waiting for Host");

    let mut buf = [0; 64];
    let mut line_buf: Vec<u8, 128> = Vec::new();
    let mut diagnostic_hist = init_history();

    loop {
        class.wait_connection().await;
        match with_timeout(Duration::from_secs(3), class.read_packet(&mut buf)).await {
            Ok(Ok(n)) => {
                for &b in &buf[..n] {
                    if !b.is_ascii() {
                        continue;
                    }
                    if b == b'\r' || b == b'\n' {
                        let Some(diagnostic_info) = parse_buffer(&line_buf) else {
                            line_buf.clear();
                            continue;
                        };
                        clear_screen(&mut display);

                        for info in diagnostic_info {
                            let mut label = String::<128>::new();
                            let _ = write!(label, "{}{}", info.label, info.val_str);
                            draw_message_at_point(style, &mut display, info.screen_pos, &label);
                            set_history(&info, &mut diagnostic_hist);
                        }
                        draw_graph(&diagnostic_hist, &DiagnosticType::CpuUsage, &mut display);

                        flush_screen(&mut display);
                        line_buf.clear();
                    } else if let Err(item) = line_buf.push(b) {
                        let Some(diagnostic_info) = parse_buffer(&line_buf) else {
                            line_buf.clear();
                            let _ = line_buf.push(item);
                            continue;
                        };
                        clear_screen(&mut display);

                        for info in diagnostic_info {
                            let mut label = String::<128>::new();
                            let _ = write!(label, "{}{}", info.label, info.val_str);
                            draw_message_at_point(style, &mut display, info.screen_pos, &label);
                            set_history(&info, &mut diagnostic_hist);
                        }
                        draw_graph(&diagnostic_hist, &DiagnosticType::CpuUsage, &mut display);

                        flush_screen(&mut display);
                        line_buf.clear();
                        let _ = line_buf.push(item);
                    }
                }
            }
            Ok(Err(_)) => {
                line_buf.clear();
            }
            Err(TimeoutError) => {
                line_buf.clear();
                let message = if class.dtr() {
                    "Host Not Responding"
                } else {
                    "Waiting for Host"
                };
                clear_screen(&mut display);
                draw_message_at_point(style, &mut display, Point::new(0, 0), message);
                flush_screen(&mut display);
            }
        }
    }
}

type MyUsbDriver = Driver<'static, USB>;
type MyUsbDevice = UsbDevice<'static, MyUsbDriver>;

#[embassy_executor::task]
async fn usb_task(mut usb: MyUsbDevice) -> ! {
    usb.run().await
}


fn parse_buffer<'a>(line_buf: &'a [u8]) -> Option<Vec<DiagnosticLabelInfo<'a>, 6>> {
    if line_buf.is_empty() {
        return None;
    }
    let mut return_vec: Vec<DiagnosticLabelInfo, 6> = Vec::new();
    let data = core::str::from_utf8(&line_buf).unwrap();

    let split_data = data.split(',');
    for pair in split_data {
        if let Some((key, val_str)) = pair.split_once(':') {
            let (label, screen_y_pos, diag_type) = match key {
                s if s.eq_ignore_ascii_case("cpu") => ("CPU: ", 0, DiagnosticType::CpuUsage),
                s if s.eq_ignore_ascii_case("cpu_temp") => (">TEMP: ", 10, DiagnosticType::CpuTemp),
                s if s.eq_ignore_ascii_case("gpu_usage") => ("GPU: ", 20, DiagnosticType::GpuUsage),
                s if s.eq_ignore_ascii_case("gpu_temp") => (">TEMP: ", 30, DiagnosticType::GpuTemp),
                s if s.eq_ignore_ascii_case("mem") => ("MEM: ", 40, DiagnosticType::MemoryUsage),
                s if s.eq_ignore_ascii_case("disk") => ("DSK: ", 50, DiagnosticType::DiskUsage),
                _ => continue,
            };
            let _ = return_vec.push(DiagnosticLabelInfo {
                label,
                val_str,
                screen_pos: Point::new(0, screen_y_pos),
                diag_type,
            });
        }
    }
    Some(return_vec)
}


