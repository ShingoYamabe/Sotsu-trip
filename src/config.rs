use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub guild_id: u64,
    pub admin_ids: Vec<u64>,
    pub notify_channel_id: u64,
    pub database_path: PathBuf,
    pub font_dir: PathBuf,
    pub backup: Option<BackupConfig>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BackupConfig {
    pub dir: PathBuf,
    #[serde(default = "default_interval")]
    pub interval_hours: u64,
}

fn default_interval() -> u64 {
    24
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("設定ファイルを読めません: {}", path.display()))?;
        let cfg: Config = toml::from_str(&text).context("設定ファイルの形式が不正です")?;
        anyhow::ensure!(cfg.guild_id != 0, "guild_id が未設定です");
        anyhow::ensure!(cfg.notify_channel_id != 0, "notify_channel_id が未設定です");
        Ok(cfg)
    }

    pub fn is_admin(&self, id: u64) -> bool {
        self.admin_ids.contains(&id)
    }
}
