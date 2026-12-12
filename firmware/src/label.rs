use crate::{
    diagnostics::{DiagnosticLabelInfo, DiagnosticType},
    display::{draw_message_at_point, MyDisplay},
};

use core::fmt::Write;
use embedded_graphics::mono_font::ascii::FONT_6X10;
use embedded_graphics::mono_font::{MonoTextStyle, MonoTextStyleBuilder};
use embedded_graphics::pixelcolor::BinaryColor;
use heapless::String;

pub enum TextStyles {
    Normal,
    Highlighted,
}

pub fn get_text_style(style: TextStyles) -> MonoTextStyle<'static, BinaryColor> {
    match style {
        TextStyles::Normal => MonoTextStyle::new(&FONT_6X10, BinaryColor::On),
        TextStyles::Highlighted => MonoTextStyleBuilder::new()
            .font(&FONT_6X10)
            .text_color(BinaryColor::Off)
            .background_color(BinaryColor::On)
            .build(),
    }
}

pub fn draw_label(info: &DiagnosticLabelInfo, display: &mut MyDisplay) {
    let mut label = String::<32>::new();
    let _ = write!(label, "{}{}", info.label, info.val_str);

    let text_style = if &info.diag_type == DiagnosticType::current_diagnostic() {
        get_text_style(TextStyles::Highlighted)
    } else {
        get_text_style(TextStyles::Normal)
    };

    draw_message_at_point(text_style, display, info.screen_pos, &label);
}
