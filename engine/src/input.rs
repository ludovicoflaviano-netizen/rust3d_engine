use std::collections::HashSet;
use winit::keyboard::KeyCode;

/// Tracks which keys are currently held down. Query it with `is_down`
/// from gameplay/camera code; update it from winit's KeyboardInput event.
#[derive(Default)]
pub struct InputState {
    held: HashSet<KeyCode>,
}

impl InputState {
    pub fn handle_key(&mut self, code: KeyCode, pressed: bool) {
        if pressed {
            self.held.insert(code);
        } else {
            self.held.remove(&code);
        }
    }

    pub fn is_down(&self, code: KeyCode) -> bool {
        self.held.contains(&code)
    }
}
