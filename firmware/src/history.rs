use crate::{
    diagnostics::{parse_val, DiagnosticLabelInfo, DiagnosticType},
    layout::HISTORY_LEN,
};
use heapless::HistoryBuf;

pub struct DiagnosticHistory {
    pub cpu_history: HistoryBuf<f32, HISTORY_LEN>,
    pub cpu_temp_history: HistoryBuf<f32, HISTORY_LEN>,
    pub gpu_history: HistoryBuf<f32, HISTORY_LEN>,
    pub gpu_temp_history: HistoryBuf<f32, HISTORY_LEN>,
    pub mem_history: HistoryBuf<f32, HISTORY_LEN>,
    pub disk_history: HistoryBuf<f32, HISTORY_LEN>,
}

impl DiagnosticHistory {
    pub fn get(&self, diagnostic_type: &DiagnosticType) -> &HistoryBuf<f32, HISTORY_LEN> {
        match diagnostic_type {
            DiagnosticType::CpuUsage => &self.cpu_history,
            DiagnosticType::CpuTemp => &self.cpu_temp_history,
            DiagnosticType::GpuUsage => &self.gpu_history,
            DiagnosticType::GpuTemp => &self.gpu_temp_history,
            DiagnosticType::MemoryUsage => &self.mem_history,
            DiagnosticType::DiskUsage => &self.disk_history,
        }
    }

    pub fn get_mut(
        &mut self,
        diagnostic_type: &DiagnosticType,
    ) -> &mut HistoryBuf<f32, HISTORY_LEN> {
        match diagnostic_type {
            DiagnosticType::CpuUsage => &mut self.cpu_history,
            DiagnosticType::CpuTemp => &mut self.cpu_temp_history,
            DiagnosticType::GpuUsage => &mut self.gpu_history,
            DiagnosticType::GpuTemp => &mut self.gpu_temp_history,
            DiagnosticType::MemoryUsage => &mut self.mem_history,
            DiagnosticType::DiskUsage => &mut self.disk_history,
        }
    }

    pub fn write_history_point(&mut self, diagnostic_type: &DiagnosticType, val: f32) {
        self.get_mut(diagnostic_type).write(val);
    }
}

pub fn init_history() -> DiagnosticHistory {
    DiagnosticHistory {
        cpu_history: HistoryBuf::new(),
        cpu_temp_history: HistoryBuf::new(),
        gpu_history: HistoryBuf::new(),
        gpu_temp_history: HistoryBuf::new(),
        mem_history: HistoryBuf::new(),
        disk_history: HistoryBuf::new(),
    }
}

// parse string and add f32 value to history
pub fn set_history(diag_info: &DiagnosticLabelInfo, history: &mut DiagnosticHistory) {
    if let Some(parsed_val) = parse_val(diag_info.val_str) {
        history.write_history_point(&diag_info.diag_type, parsed_val);
    }
}
