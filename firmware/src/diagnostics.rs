use embedded_graphics::geometry::Point;

pub enum DiagnosticType {
    CpuUsage,
    CpuTemp,
    GpuUsage,
    GpuTemp,
    MemoryUsage,
    DiskUsage,
}

pub struct DiagnosticLabelInfo<'a> {
    pub label: &'a str,
    pub val_str: &'a str,
    pub screen_pos: Point,
    pub diag_type: DiagnosticType,
}

pub fn parse_val(val: &str) -> Option<f32> {
    let trimmed_val = val.trim_end_matches("%").trim_end_matches("GB");

    let parsed_val = trimmed_val.parse::<f32>().ok()?;
    if !parsed_val.is_finite() || parsed_val < 0. {
        return None;
    }
    Some(parsed_val)
}
