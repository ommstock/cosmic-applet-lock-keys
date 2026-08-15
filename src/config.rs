// SPDX-License-Identifier: GPL-3.0-or-later

use cosmic::cosmic_config::{self, cosmic_config_derive::CosmicConfigEntry, CosmicConfigEntry};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, CosmicConfigEntry, Serialize, Deserialize, Eq, PartialEq)]
#[version = 1]
pub struct Config {
    #[serde(default = "default_true")]
    pub show_num_lock: bool,
    #[serde(default = "default_true")]
    pub show_caps_lock: bool,
    #[serde(default = "default_false")]
    pub show_scroll_lock: bool,
}

fn default_true() -> bool {
    true
}

fn default_false() -> bool {
    false
}

impl Default for Config {
    fn default() -> Self {
        Self {
            show_num_lock: true,
            show_caps_lock: true,
            show_scroll_lock: false,
        }
    }
}
