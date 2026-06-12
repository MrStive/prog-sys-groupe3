/// Gestion des signaux Unix (Ctrl+C, Ctrl+Z, etc.)
use signal_hook::consts::signal::*;
use signal_hook::iterator::Signals;
use std::sync::{Arc, Mutex};

pub struct SignalHandler {
    signals: Signals,
    sigint_received: Arc<Mutex<bool>>,
    sigtstp_received: Arc<Mutex<bool>>,
}

impl SignalHandler {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let signals = Signals::new(&[SIGINT, SIGTSTP])?;

        Ok(SignalHandler {
            signals,
            sigint_received: Arc::new(Mutex::new(false)),
            sigtstp_received: Arc::new(Mutex::new(false)),
        })
    }

    pub fn check_signals(&mut self) -> SignalStatus {
        for sig in self.signals.pending() {
            match sig {
                SIGINT => {
                    *self.sigint_received.lock().unwrap() = true;
                    return SignalStatus::Interrupted;
                }
                SIGTSTP => {
                    *self.sigtstp_received.lock().unwrap() = true;
                    return SignalStatus::Stopped;
                }
                _ => {}
            }
        }

        SignalStatus::None
    }

    pub fn clear_sigint(&mut self) {
        *self.sigint_received.lock().unwrap() = false;
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SignalStatus {
    None,
    Interrupted,
    Stopped,
}
