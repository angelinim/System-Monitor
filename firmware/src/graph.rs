use embedded_graphics::{
    geometry::{Point, Size},
    pixelcolor::BinaryColor,
    primitives::{Line, Primitive, PrimitiveStyle, Rectangle},
    Drawable,
};

use crate::{
    diagnostics::DiagnosticType,
    display::MyDisplay,
    history::DiagnosticHistory,
    layout::{
        GRAPH_BOTTOM, GRAPH_START, GRAPH_TOP, GRAPH_WIDTH, HISTORY_LEN, PLOT_BOTTOM, PLOT_START,
        PLOT_TOP,
    },
};

// draw each point of the history on the graph
pub fn draw_graph(
    history: &DiagnosticHistory,
    diag_type: &DiagnosticType,
    display: &mut MyDisplay,
) {
    Rectangle::new(
        Point::new(GRAPH_START, GRAPH_TOP),
        Size::new(GRAPH_WIDTH as u32, (GRAPH_BOTTOM - GRAPH_TOP + 1) as u32),
    )
    .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 1))
    .draw(display)
    .unwrap();

    let hist = history.get(diag_type);
    let actual_hist_len = hist.len();
    for (i, hist_val) in hist.oldest_ordered().enumerate() {
        // could use a match on diagnostic type to decide on min and max values.
        let (min, max) = diag_type.range();
        let y = convert_val_to_y(min, max, *hist_val);
        let x = PLOT_START + (HISTORY_LEN - actual_hist_len) as i32 + i as i32;
        Line::new(Point::new(x, y), Point::new(x, PLOT_BOTTOM))
            .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 1))
            .draw(display)
            .unwrap();
    }
}

pub fn convert_val_to_y(min: f32, max: f32, val: f32) -> i32 {
    let fraction = ((val - min) / (max - min)).clamp(0., 1.);
    (PLOT_BOTTOM as f32 - ((PLOT_BOTTOM - PLOT_TOP) as f32 * fraction)) as i32
}
