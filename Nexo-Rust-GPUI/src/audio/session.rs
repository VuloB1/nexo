use std::path::PathBuf;

#[derive(Clone, Debug, Default)]
pub struct AudioSession {
    pub id: u32,
    pub name: String,
    pub volume: f32,
    pub is_muted: bool,
    pub process_id: u32,
    pub icon_path: Option<PathBuf>,
}

impl AudioSession {
    pub fn new(id: u32, name: String, volume: f32, is_muted: bool, process_id: u32) -> Self {
        Self {
            id,
            name,
            volume,
            is_muted,
            process_id,
            icon_path: None,
        }
    }

    pub fn to_display_string(&self) -> String {
        if self.is_muted {
            format!("Muted ({})", self.name)
        } else {
            format!("{} ({}%)", self.name, (self.volume * 100.0) as u32)
        }
    }
}
