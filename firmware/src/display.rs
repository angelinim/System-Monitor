use embassy_rp::i2c::I2c;
use embedded_graphics::draw_target::DrawTarget;
use embedded_graphics::geometry::Point;
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::text::{Baseline, Text};
use embedded_graphics::Drawable;
use ssd1306::prelude::*;
use ssd1306::Ssd1306;

pub type MyDisplay = Ssd1306<
    I2CInterface<I2c<'static, embassy_rp::peripherals::I2C0, embassy_rp::i2c::Blocking>>,
    DisplaySize128x64,
    ssd1306::mode::BufferedGraphicsMode<DisplaySize128x64>,
>;

pub fn draw_message_at_point(
    style: MonoTextStyle<'static, BinaryColor>,
    display: &mut MyDisplay,
    pos: Point,
    message: &str,
) {
    Text::with_baseline(message, pos, style, Baseline::Top)
        .draw(display)
        .unwrap();
}

pub fn clear_screen(display: &mut MyDisplay) {
    display.clear(BinaryColor::Off).unwrap();
}

pub fn flush_screen(display: &mut MyDisplay) {
    display.flush().unwrap();
}
