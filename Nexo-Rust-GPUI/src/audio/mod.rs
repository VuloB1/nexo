pub mod session;
use session::AudioSession;
use std::sync::{Arc, Mutex};

pub struct AudioManager {
    pub sessions: Arc<Mutex<Vec<AudioSession>>>,
}

impl AudioManager {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Obtiene las sesiones de audio activas del sistema.
    /// Esta función se actualizará para usar la API Core Audio de Windows.
    pub fn update_sessions(&self) {
        let mut sessions = self.sessions.lock().unwrap();

        // Simulando la obtención de datos para la UI inicial.
        // En la implementación final, esto se reemplazará por llamadas a MMDeviceAPI.
        sessions.clear();
        sessions.push(AudioSession::new(1, "Spotify".to_string(), 0.68, false, 1234));
        sessions.push(AudioSession::new(2, "Chrome".to_string(), 0.50, false, 5678));
        sessions.push(AudioSession::new(3, "System Sounds".to_string(), 0.75, true, 0));
    }

    pub fn get_sessions(&self) -> Vec<AudioSession> {
        self.sessions.lock().unwrap().clone()
    }
}
