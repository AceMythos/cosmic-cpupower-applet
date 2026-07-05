use cosmic::cosmic_config::{self, cosmic_config_derive::CosmicConfigEntry, CosmicConfigEntry};

#[derive(Debug, Clone, CosmicConfigEntry, Eq, PartialEq)]
#[version = 1]
pub struct Config {
    pub min_freq: u32,
    pub max_freq: u32,
    pub turbo_boost: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            min_freq: 0,
            max_freq: 100,
            turbo_boost: true,
        }
    }
}
