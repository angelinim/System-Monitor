#![no_std]
#![no_main]

mod diagnostics;
mod display;
mod graph;
mod history;
mod label;
mod layout;

use diagnostics::{DiagnosticType, parse_buffer, parse_val};
use display::{clear_screen, draw_message_at_point, flush_screen};
use embassy_futures::select::{Either, select};
use embassy_rp::gpio::{Input, Pull};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::signal::Signal;
use graph::draw_graph;
use history::DiagnosticHistory;
use label::{TextStyles, draw_label, get_text_style};

use embassy_executor::Spawner;
use embassy_rp::bind_interrupts;
use embassy_rp::i2c::{self, I2c};
use embassy_rp::peripherals::USB;
use embassy_rp::usb::{Driver, InterruptHandler};
use embassy_time::{Duration, TimeoutError, Timer, with_timeout};
use embassy_usb::UsbDevice;
use embassy_usb::class::cdc_acm::{CdcAcmClass, State};
use embedded_graphics::prelude::*;
use heapless::Vec;
use panic_halt as _;
use ssd1306::prelude::*;
use ssd1306::{I2CDisplayInterface, Ssd1306};
use static_cell::StaticCell;

bind_interrupts!(struct Irqs {
   USBCTRL_IRQ => InterruptHandler<USB>;
});

static REDRAW_SIGNAL: Signal<CriticalSectionRawMutex, ()> = Signal::new();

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

        embassy_usb::Builder::new(
            driver,
            config,
            CONFIG_DESCRIPTOR.init([0; 256]),
            BOS_DESCRIPTOR.init([0; 256]),
            &mut [],
            CONTROL_BUF.init([0; 64]),
        )
    };

    let mut class = {
        static STATE: StaticCell<State> = StaticCell::new();
        let state = STATE.init(State::new());
        CdcAcmClass::new(&mut builder, state, 64)
    };

    let usb = builder.build();
    let button = Input::new(p.PIN_15, Pull::Up);

    let sda = p.PIN_4;
    let scl = p.PIN_5;

    let i2c = I2c::new_blocking(p.I2C0, scl, sda, i2c::Config::default());
    let interface = I2CDisplayInterface::new(i2c);
    let mut display = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();
    display.init().unwrap();

    draw_message_at_point(
        get_text_style(TextStyles::Normal),
        &mut display,
        Point::new(0, 0),
        "Waiting for Host",
    );

    let mut buf = [0; 64];
    let mut line_buf: Vec<u8, 128> = Vec::new();
    let mut diagnostic_hist = DiagnosticHistory::new();

    spawner.spawn(usb_task(usb).unwrap());
    spawner.spawn(button_task(button).unwrap());

    loop {
        class.wait_connection().await;
        match select(
            REDRAW_SIGNAL.wait(),
            with_timeout(Duration::from_secs(3), class.read_packet(&mut buf)),
        )
        .await
        {
            Either::First(()) => {
                // redraw logic.
                // what information do I need to draw?
            },
            Either::Second(res) => match res {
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
                            let cur_diag = DiagnosticType::current_diagnostic();

                            for info in diagnostic_info {
                                draw_label(&info, &mut display, cur_diag);
                                if let Some(val) = parse_val(info.val_str) {
                                    diagnostic_hist.push_history_value(&info.diag_type, val);
                                }
                            }
                            draw_graph(&diagnostic_hist, cur_diag, &mut display);

                            flush_screen(&mut display);
                            line_buf.clear();
                        } else if let Err(item) = line_buf.push(b) {
                            let Some(diagnostic_info) = parse_buffer(&line_buf) else {
                                line_buf.clear();
                                let _ = line_buf.push(item);
                                continue;
                            };
                            clear_screen(&mut display);
                            let cur_diag = DiagnosticType::current_diagnostic();

                            for info in diagnostic_info {
                                draw_label(&info, &mut display, cur_diag);
                                if let Some(val) = parse_val(info.val_str) {
                                    diagnostic_hist.push_history_value(&info.diag_type, val);
                                }
                            }
                            draw_graph(&diagnostic_hist, cur_diag, &mut display);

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
                    draw_message_at_point(
                        get_text_style(TextStyles::Normal),
                        &mut display,
                        Point::new(0, 0),
                        message,
                    );
                    flush_screen(&mut display);
                }
            },
        }
    }
}

type MyUsbDriver = Driver<'static, USB>;
type MyUsbDevice = UsbDevice<'static, MyUsbDriver>;

#[embassy_executor::task]
async fn usb_task(mut usb: MyUsbDevice) -> ! {
    usb.run().await
}

#[embassy_executor::task]
async fn button_task(mut button: Input<'static>) {
    loop {
        button.wait_for_falling_edge().await;
        DiagnosticType::next_diagnostic_type();
        REDRAW_SIGNAL.signal(());
        Timer::after_millis(15).await;
        button.wait_for_high().await;
        Timer::after_millis(15).await;
    }
}

async fn redraw_screen() {}
