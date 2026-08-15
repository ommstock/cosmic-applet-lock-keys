// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LockState {
    pub num_lock: bool,
    pub caps_lock: bool,
    pub scroll_lock: bool,
}

impl LockState {
    pub fn read() -> Self {
        let mut state = LockState::default();

        if let Ok(entries) = fs::read_dir("/sys/class/leds") {
            for entry in entries.flatten() {
                let file_name = entry.file_name();
                let name = file_name.to_string_lossy();

                if name.contains("numlock") {
                    if is_led_on(&entry.path()) {
                        state.num_lock = true;
                    }
                } else if name.contains("capslock") {
                    if is_led_on(&entry.path()) {
                        state.caps_lock = true;
                    }
                } else if name.contains("scrolllock") {
                    if is_led_on(&entry.path()) {
                        state.scroll_lock = true;
                    }
                }
            }
        }

        state
    }
}

fn is_led_on(led_dir: &Path) -> bool {
    let brightness_path = led_dir.join("brightness");
    if let Ok(content) = fs::read_to_string(brightness_path) {
        let trimmed = content.trim();
        if trimmed != "0" && !trimmed.is_empty() {
            return true;
        }
    }
    false
}
