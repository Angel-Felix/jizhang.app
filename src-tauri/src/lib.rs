use rusqlite::Connection;
use tauri::Manager;

mod db;
mod settings;

#[tauri::command]
fn add_expense(
    amount: f64,
    kind: String,
    category_l1: String,
    category_l2: String,
    date: String,
    note: String,
) -> Result<String, String> {
    let kind = if kind == "income" { "income" } else { "expense" };
    let db_path = get_db_path();
    let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;
    db::init_tables(&conn).map_err(|e| e.to_string())?;
    db::insert_expense(
        &conn,
        (amount * 100.0).round() as i64,
        &kind,
        &category_l1,
        &category_l2,
        &date,
        &note,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_expenses(month: Option<String>, date: Option<String>) -> Result<Vec<db::Expense>, String> {
    let db_path = get_db_path();
    let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;
    db::init_tables(&conn).map_err(|e| e.to_string())?;
    db::query_expenses_filtered(&conn, month.as_deref(), None, None, date.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_monthly_stats(month: String, date: Option<String>) -> Result<db::MonthlyStats, String> {
    let db_path = get_db_path();
    let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;
    db::init_tables(&conn).map_err(|e| e.to_string())?;
    db::calc_monthly_stats(&conn, &month, date.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_monthly_trend(months: i64) -> Result<Vec<db::TrendPoint>, String> {
    let db_path = get_db_path();
    let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;
    db::init_tables(&conn).map_err(|e| e.to_string())?;
    db::query_monthly_trend(&conn, months).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_net_worth_trend(months: i64) -> Result<Vec<db::NetWorthPoint>, String> {
    let db_path = get_db_path();
    let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;
    db::init_tables(&conn).map_err(|e| e.to_string())?;
    db::query_net_worth_trend(&conn, months).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_daily_trend(month: String) -> Result<Vec<db::DayPoint>, String> {
    let db_path = get_db_path();
    let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;
    db::init_tables(&conn).map_err(|e| e.to_string())?;
    db::query_daily_trend(&conn, &month).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_category_stats_year(year: String) -> Result<Vec<db::CategoryStat>, String> {
    let db_path = get_db_path();
    let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;
    db::init_tables(&conn).map_err(|e| e.to_string())?;
    db::calc_category_stats_year(&conn, &year).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_yearly_trend(years: i64) -> Result<Vec<db::TrendPoint>, String> {
    let db_path = get_db_path();
    let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;
    db::init_tables(&conn).map_err(|e| e.to_string())?;
    db::query_yearly_trend(&conn, years).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_yearly_stats(year: String) -> Result<db::YearlyStats, String> {
    let db_path = get_db_path();
    let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;
    db::init_tables(&conn).map_err(|e| e.to_string())?;
    db::calc_yearly_stats(&conn, &year).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_category_stats(month: String, date: Option<String>) -> Result<Vec<db::CategoryStat>, String> {
    let db_path = get_db_path();
    let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;
    db::init_tables(&conn).map_err(|e| e.to_string())?;
    db::calc_category_stats(&conn, &month, date.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_app_settings() -> Result<settings::AppSettings, String> {
    Ok(settings::load())
}

#[tauri::command]
fn reorder_categories(kind: String, ordered: Vec<db::GroupOrder>) -> Result<String, String> {
    let kind = if kind == "income" { "income" } else { "expense" };
    let db_path = get_db_path();
    let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;
    db::init_tables(&conn).map_err(|e| e.to_string())?;
    db::reorder_categories(&conn, kind, &ordered)
}

#[tauri::command]
fn set_app_settings(
    layout: String,
    font_scale: f64,
    quick_add_button: bool,
    theme: String,
    home_scope: String,
) -> Result<(), String> {
    // 保留备份时间等其他字段
    let mut s = settings::load();
    s.layout = layout;
    s.font_scale = font_scale;
    s.quick_add_button = quick_add_button;
    s.theme = theme;
    s.home_scope = if matches!(home_scope.as_str(), "day" | "month" | "year") {
        home_scope
    } else {
        "year".to_string()
    };
    settings::save(&s)
}

/// 分类图标(emoji)校验:去空白、限长,非法时退回空
fn validate_icon(icon: &str) -> String {
    let icon = icon.trim().to_string();
    if icon.chars().count() > 16 {
        String::new()
    } else {
        icon
    }
}

fn validate_category_name(name: &str) -> Result<String, String> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err("分类名称不能为空".to_string());
    }
    if name.chars().count() > 12 {
        return Err("分类名称过长（最多 12 个字）".to_string());
    }
    Ok(name)
}

#[tauri::command]
fn get_categories(kind: String) -> Result<Vec<db::CategoryGroup>, String> {
    let kind = if kind == "income" { "income" } else { "expense" };
    let db_path = get_db_path();
    let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;
    db::init_tables(&conn).map_err(|e| e.to_string())?;
    db::query_categories(&conn, kind).map_err(|e| e.to_string())
}

#[tauri::command]
fn add_category_l1(kind: String, l1: String, icon: String) -> Result<String, String> {
    let kind = if kind == "income" { "income" } else { "expense" };
    let l1 = validate_category_name(&l1)?;
    let icon = validate_icon(&icon);
    let db_path = get_db_path();
    let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;
    db::init_tables(&conn).map_err(|e| e.to_string())?;
    db::add_category_l1(&conn, kind, &l1, &icon)
}

#[tauri::command]
fn add_category_l2(kind: String, l1: String, l2: String, icon: String) -> Result<String, String> {
    let kind = if kind == "income" { "income" } else { "expense" };
    let l2 = validate_category_name(&l2)?;
    let icon = validate_icon(&icon);
    let db_path = get_db_path();
    let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;
    db::init_tables(&conn).map_err(|e| e.to_string())?;
    db::add_category_l2(&conn, kind, &l1, &l2, &icon)
}

#[tauri::command]
fn rename_category_l1(kind: String, old_l1: String, new_l1: String) -> Result<String, String> {
    let kind = if kind == "income" { "income" } else { "expense" };
    let new_l1 = validate_category_name(&new_l1)?;
    let db_path = get_db_path();
    let mut conn = Connection::open(&db_path).map_err(|e| e.to_string())?;
    db::init_tables(&conn).map_err(|e| e.to_string())?;
    db::rename_category_l1(&mut conn, kind, &old_l1, &new_l1)
}

#[tauri::command]
fn rename_category_l2(
    kind: String,
    l1: String,
    old_l2: String,
    new_l2: String,
) -> Result<String, String> {
    let kind = if kind == "income" { "income" } else { "expense" };
    let new_l2 = validate_category_name(&new_l2)?;
    let db_path = get_db_path();
    let mut conn = Connection::open(&db_path).map_err(|e| e.to_string())?;
    db::init_tables(&conn).map_err(|e| e.to_string())?;
    db::rename_category_l2(&mut conn, kind, &l1, &old_l2, &new_l2)
}

#[tauri::command]
fn delete_category_l1(kind: String, l1: String) -> Result<String, String> {
    let kind = if kind == "income" { "income" } else { "expense" };
    let db_path = get_db_path();
    let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;
    db::init_tables(&conn).map_err(|e| e.to_string())?;
    db::delete_category_l1(&conn, kind, &l1)
}

#[tauri::command]
fn delete_category_l2(kind: String, l1: String, l2: String) -> Result<String, String> {
    let kind = if kind == "income" { "income" } else { "expense" };
    let db_path = get_db_path();
    let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;
    db::init_tables(&conn).map_err(|e| e.to_string())?;
    db::delete_category_l2(&conn, kind, &l1, &l2)
}

#[tauri::command]
fn update_expense(
    id: i64,
    amount: f64,
    kind: String,
    category_l1: String,
    category_l2: String,
    date: String,
    note: String,
) -> Result<String, String> {
    let kind = if kind == "income" { "income" } else { "expense" };
    let db_path = get_db_path();
    let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;
    db::init_tables(&conn).map_err(|e| e.to_string())?;
    db::update_expense(
        &conn,
        id,
        (amount * 100.0).round() as i64,
        kind,
        &category_l1,
        &category_l2,
        &date,
        &note,
    )
    .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => format!("未找到第 {} 条记录", id),
            other => other.to_string(),
        })?;
    Ok(format!("第 {} 条记录已更新", id))
}

#[tauri::command]
fn delete_expense(id: i64) -> Result<String, String> {
    let db_path = get_db_path();
    let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;
    db::init_tables(&conn).map_err(|e| e.to_string())?;
    db::delete_expense(&conn, id).map_err(|e| match e {
        rusqlite::Error::QueryReturnedNoRows => format!("未找到第 {} 条记录", id),
        other => other.to_string(),
    })?;
    Ok(format!("第 {} 条记录已删除", id))
}

#[tauri::command]
async fn export_csv_file(
    app: tauri::AppHandle,
    month: Option<String>,
    category_l1: Option<String>,
    keyword: Option<String>,
) -> Result<String, String> {
    let db_path = get_db_path();
    let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;
    db::init_tables(&conn).map_err(|e| e.to_string())?;
    let csv = db::export_to_csv(
        &conn,
        month.as_deref(),
        category_l1.as_deref(),
        keyword.as_deref(),
    )
    .map_err(|e| e.to_string())?;

    let month_str = month.unwrap_or_else(|| "全部".to_string());
    let default_name = format!("记账_{}.csv", month_str);

    use tauri_plugin_dialog::DialogExt;
    let file_path = app
        .dialog()
        .file()
        .add_filter("CSV 文件", &["csv"])
        .set_file_name(&default_name)
        .blocking_save_file();

    match file_path {
        Some(path) => {
            let path_buf = path.as_path().ok_or("路径错误".to_string())?;
            std::fs::write(&path_buf, csv).map_err(|e| format!("写入文件失败：{}", e))?;
            Ok(format!("已导出到：{}", path_buf.display()))
        }
        None => Err("已取消导出".to_string()),
    }
}

#[tauri::command]
async fn import_csv_file(app: tauri::AppHandle) -> Result<String, String> {
    use tauri_plugin_dialog::DialogExt;
    let file_path = app
        .dialog()
        .file()
        .add_filter("CSV 文件", &["csv"])
        .blocking_pick_file();
    let Some(path) = file_path else {
        return Err("已取消导入".to_string());
    };
    let path_buf = path.as_path().ok_or("路径错误".to_string())?;
    let text = std::fs::read_to_string(&path_buf).map_err(|e| format!("读取文件失败：{}", e))?;

    let db_path = get_db_path();
    let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;
    db::init_tables(&conn).map_err(|e| e.to_string())?;

    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(true)
        .flexible(true)
        .from_reader(text.as_bytes());

    let mut imported = 0usize;
    let mut skipped = 0usize;
    for rec in rdr.records() {
        let rec = rec.map_err(|e| format!("解析失败：{}", e))?;
        if rec.len() < 7 {
            skipped += 1;
            continue;
        }
        let amount: f64 = rec
            .get(1)
            .unwrap_or("")
            .trim()
            .parse()
            .map_err(|_| "金额列无效，无法导入".to_string())?;
        if amount <= 0.0 {
            skipped += 1;
            continue;
        }
        let cents = (amount * 100.0).round() as i64;
        let l1 = rec.get(2).unwrap_or("").trim().to_string();
        let l2 = rec.get(3).unwrap_or("").trim().to_string();
        let date = rec.get(4).unwrap_or("").trim().to_string();
        let note = rec.get(5).unwrap_or("").trim().to_string();
        let kind_raw = rec.get(7).unwrap_or("支出").trim();
        let kind = if kind_raw == "收入" { "income" } else { "expense" };
        if l1.is_empty() || l2.is_empty() || date.is_empty() {
            skipped += 1;
            continue;
        }
        if db::expense_exists(&conn, cents, kind, &l1, &l2, &date, &note)
            .map_err(|e| e.to_string())?
        {
            skipped += 1;
            continue;
        }
        db::insert_expense(&conn, cents, kind, &l1, &l2, &date, &note)
            .map_err(|e| e.to_string())?;
        imported += 1;
    }
    Ok(format!(
        "导入完成：成功 {} 条，跳过 {} 条（重复或格式无效）",
        imported, skipped
    ))
}

#[tauri::command]
async fn export_xlsx_file(
    app: tauri::AppHandle,
    month: Option<String>,
    category_l1: Option<String>,
    keyword: Option<String>,
) -> Result<String, String> {
    let db_path = get_db_path();
    let conn = Connection::open(&db_path).map_err(|e| e.to_string())?;
    db::init_tables(&conn).map_err(|e| e.to_string())?;
    let data = db::export_to_xlsx(
        &conn,
        month.as_deref(),
        category_l1.as_deref(),
        keyword.as_deref(),
    )?;

    let month_str = month.unwrap_or_else(|| "全部".to_string());
    let default_name = format!("记账_{}.xlsx", month_str);

    use tauri_plugin_dialog::DialogExt;
    let file_path = app
        .dialog()
        .file()
        .add_filter("Excel 文件", &["xlsx"])
        .set_file_name(&default_name)
        .blocking_save_file();

    match file_path {
        Some(path) => {
            let path_buf = path.as_path().ok_or("路径错误".to_string())?;
            std::fs::write(&path_buf, data).map_err(|e| format!("写入文件失败：{}", e))?;
            Ok(format!("已导出到：{}", path_buf.display()))
        }
        None => Err("已取消导出".to_string()),
    }
}

#[tauri::command]
async fn backup_db(app: tauri::AppHandle) -> Result<String, String> {
    let db_path = get_db_path();
    if !std::path::Path::new(&db_path).exists() {
        return Err("数据库文件不存在，无法备份".to_string());
    }

    use tauri_plugin_dialog::DialogExt;
    let default_name = format!(
        "记账备份_{}.db",
        chrono::Local::now().format("%Y%m%d_%H%M%S")
    );
    let file_path = app
        .dialog()
        .file()
        .add_filter("数据库备份", &["db"])
        .set_file_name(&default_name)
        .blocking_save_file();

    match file_path {
        Some(path) => {
            let path_buf = path.as_path().ok_or("路径错误".to_string())?;
            std::fs::copy(&db_path, &path_buf)
                .map_err(|e| format!("备份失败：{}", e))?;
            // 记录备份时间(用于备份提醒)
            let mut s = settings::load();
            s.last_backup_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .ok()
                .map(|d| d.as_millis() as i64);
            let _ = settings::save(&s);
            Ok(format!("备份成功：{}", path_buf.display()))
        }
        None => Err("已取消备份".to_string()),
    }
}

#[tauri::command]
async fn restore_db(app: tauri::AppHandle) -> Result<String, String> {
    let db_path = get_db_path();

    use tauri_plugin_dialog::DialogExt;
    let file_path = app
        .dialog()
        .file()
        .add_filter("数据库备份", &["db"])
        .blocking_pick_file();

    match file_path {
        Some(path) => {
            let path_buf = path.as_path().ok_or("路径错误".to_string())?;

            // 校验所选文件确实是 SQLite 数据库
            let head = std::fs::read(&path_buf)
                .map_err(|e| format!("读取备份文件失败：{}", e))?;
            if !head.starts_with(b"SQLite format 3") {
                return Err("所选文件不是有效的记账数据库备份".to_string());
            }

            // 还原前先自动备份当前数据，防止选错文件导致数据丢失
            if std::path::Path::new(&db_path).exists() {
                if let Some(parent) = std::path::Path::new(&db_path).parent() {
                    let backup_dir = parent.join("backups");
                    std::fs::create_dir_all(&backup_dir).ok();
                    let auto_name = format!(
                        "恢复前自动备份_{}.db",
                        chrono::Local::now().format("%Y%m%d_%H%M%S")
                    );
                    std::fs::copy(&db_path, backup_dir.join(&auto_name))
                        .map_err(|e| format!("自动备份当前数据失败：{}", e))?;
                }
            }

            std::fs::copy(&path_buf, &db_path)
                .map_err(|e| format!("恢复失败：{}", e))?;
            Ok("恢复成功：账本已替换为备份内容（恢复前的数据已自动备份保存）".to_string())
        }
        None => Err("已取消恢复".to_string()),
    }
}

fn get_db_path() -> String {
    let app_dir = dirs_next().unwrap_or_else(|| std::path::PathBuf::from("."));
    app_dir.join("jizhang.db").to_string_lossy().to_string()
}

fn dirs_next() -> Option<std::path::PathBuf> {
    // 允许通过环境变量自定义数据目录（迁移/便携使用）
    if let Ok(dir) = std::env::var("JIZHANG_DATA_DIR") {
        return Some(std::path::PathBuf::from(dir));
    }
    #[cfg(target_os = "windows")]
    {
        // 2026-08-14 决策：数据放 D 盘，缓解 C 盘空间紧张；D 盘不存在时退回 APPDATA
        let d = std::path::PathBuf::from("D:\\JizhangData");
        if d.exists() || std::path::Path::new("D:\\").exists() {
            return Some(d);
        }
        std::env::var("APPDATA")
            .ok()
            .map(|p| std::path::PathBuf::from(p).join("记账"))
    }
    #[cfg(target_os = "macos")]
    {
        dirs_next_mac()
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        dirs_next_linux()
    }
}

#[cfg(target_os = "macos")]
fn dirs_next_mac() -> Option<std::path::PathBuf> {
    std::env::var("HOME")
        .ok()
        .map(|p| std::path::PathBuf::from(p).join("Library").join("Application Support").join("记账"))
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn dirs_next_linux() -> Option<std::path::PathBuf> {
    std::env::var("HOME")
        .ok()
        .map(|p| std::path::PathBuf::from(p).join(".local").join("share").join("记账"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            add_expense,
            get_expenses,
            get_monthly_stats,
            get_category_stats,
            get_category_stats_year,
            get_monthly_trend,
            get_yearly_trend,
            get_yearly_stats,
            get_net_worth_trend,
            get_daily_trend,
            export_csv_file,
            import_csv_file,
            update_expense,
            delete_expense,
            export_xlsx_file,
            backup_db,
            restore_db,
            get_categories,
            add_category_l1,
            add_category_l2,
            rename_category_l1,
            rename_category_l2,
            delete_category_l1,
            delete_category_l2,
            get_app_settings,
            set_app_settings,
            reorder_categories,
        ])
        .setup(|_app| {
            // Ensure data directory exists
            let db_path = get_db_path();
            if let Some(parent) = std::path::Path::new(&db_path).parent() {
                std::fs::create_dir_all(parent).ok();
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("启动应用失败");
}
