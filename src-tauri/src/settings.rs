use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// 应用设置(存储于数据目录 settings.json)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppSettings {
    /// 内容布局:center / left / right
    pub layout: String,
    /// 界面字号系数:0.9 / 1 / 1.1
    pub font_scale: f64,
    /// 账单页是否显示右下角「记一笔」悬浮按钮
    pub quick_add_button: bool,
    /// 主题:light / dark / system
    pub theme: String,
    /// 主页(统计页)默认视图:day / month / year
    pub home_scope: String,
    /// 上次备份时间(epoch 毫秒;None 表示从未备份)
    pub last_backup_at: Option<i64>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            layout: "center".to_string(),
            font_scale: 1.0,
            quick_add_button: true,
            theme: "light".to_string(),
            home_scope: "year".to_string(),
            last_backup_at: None,
        }
    }
}

fn settings_path() -> PathBuf {
    let dir = crate::dirs_next().unwrap_or_else(|| PathBuf::from("."));
    dir.join("settings.json")
}

pub fn load() -> AppSettings {
    match std::fs::read_to_string(settings_path()) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
        Err(_) => AppSettings::default(),
    }
}

pub fn save(settings: &AppSettings) -> Result<(), String> {
    let path = settings_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map_err(|e| format!("写入设置失败：{}", e))
}
