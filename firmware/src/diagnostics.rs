use embedded_graphics::geometry::Point;
use heapless::Vec;
use portable_atomic::{AtomicU8, Ordering};

pub const TOTAL_MEM_GB: f32 = 31.3;
pub const SELECTED_DIAGNOSTIC: AtomicU8 = AtomicU8::new(0);
pub const NUM_OF_DIAGNOSTICS: isize = 6;

pub enum DiagnosticType {
    CpuUsage = 0,
    CpuTemp = 1,
    GpuUsage = 2,
    GpuTemp = 3,
    MemoryUsage = 4,
    DiskUsage = 5,
}

pub const GRAPH_ORDERING: [DiagnosticType; 6] = [
    DiagnosticType::CpuUsage,
    DiagnosticType::CpuTemp,
    DiagnosticType::GpuUsage,
    DiagnosticType::GpuTemp,
    DiagnosticType::MemoryUsage,
    DiagnosticType::DiskUsage,
];

impl DiagnosticType {
    pub fn range(&self) -> (f32, f32) {
        match self {
            DiagnosticType::CpuUsage => (0., 100.),
            DiagnosticType::CpuTemp => (20., 100.),
            DiagnosticType::GpuUsage => (0., 100.),
            DiagnosticType::GpuTemp => (20., 100.),
            DiagnosticType::MemoryUsage => (0., TOTAL_MEM_GB),
            DiagnosticType::DiskUsage => (0., 100.),
        }
    }

    pub fn current_diagnostic() -> Result<DiagnosticType, &'static str> {
        let val = SELECTED_DIAGNOSTIC.load(Ordering::Relaxed);
        match val {
            0 => Ok(DiagnosticType::CpuUsage),
            1 => Ok(DiagnosticType::CpuTemp),
            2 => Ok(DiagnosticType::GpuUsage),
            3 => Ok(DiagnosticType::GpuTemp),
            4 => Ok(DiagnosticType::MemoryUsage),
            5 => Ok(DiagnosticType::DiskUsage),
            _ => Err("invalid diagnostic type selected"),
        }
    }

    pub fn next_diagnostic_type() {
        let mut val = SELECTED_DIAGNOSTIC.load(Ordering::Relaxed);
        val = (val as isize + 1).rem_euclid(NUM_OF_DIAGNOSTICS) as u8;
        SELECTED_DIAGNOSTIC.swap(val, Ordering::Relaxed);
    }
}

pub struct DiagnosticLabelInfo<'a> {
    pub label: &'a str,
    pub val_str: &'a str,
    pub screen_pos: Point,
    pub diag_type: DiagnosticType,
}

pub fn parse_buffer<'a>(line_buf: &'a [u8]) -> Option<Vec<DiagnosticLabelInfo<'a>, 6>> {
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

pub fn parse_val(val: &str) -> Option<f32> {
    let trimmed_val = val.trim_end_matches("%").trim_end_matches("GB");

    let parsed_val = trimmed_val.parse::<f32>().ok()?;
    if !parsed_val.is_finite() || parsed_val < 0. {
        return None;
    }
    Some(parsed_val)
}
