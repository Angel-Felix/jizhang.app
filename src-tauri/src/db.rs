use rusqlite::{Connection, Result as SqliteResult, params};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Expense {
    pub id: i64,
    pub amount: f64,
    pub category_l1: String,
    pub category_l2: String,
    pub date: String,
    pub note: String,
    pub created_at: String,
    /// expense 支出 / income 收入
    pub kind: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonthlyStats {
    /// 本月支出
    pub total: f64,
    /// 本月收入
    pub income: f64,
    /// 结余(收入-支出)
    pub balance: f64,
    /// 净资产(有史以来 收入-支出 的累计)
    pub net_worth: f64,
    pub count: i64,
    pub avg_daily: f64,
    pub days_in_month: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CategoryStat {
    pub category_l1: String,
    pub total: f64,
    pub percentage: f64,
    pub count: i64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryL2 {
    pub name: String,
    pub is_default: bool,
    /// 图标(emoji,可为空)
    pub icon: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CategoryGroup {
    pub l1: String,
    pub l2: Vec<CategoryL2>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TrendPoint {
    pub month: String,
    /// 支出
    pub total: f64,
    /// 收入
    pub income: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NetWorthPoint {
    pub month: String,
    pub net: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DayPoint {
    pub day: String,
    pub total: f64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct YearlyStats {
    pub total: f64,
    pub income: f64,
    pub balance: f64,
    pub net_worth: f64,
    pub count: i64,
}

pub fn init_tables(conn: &Connection) -> SqliteResult<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS expenses (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            amount REAL NOT NULL,
            amount_cents INTEGER NOT NULL DEFAULT 0,
            category_l1 TEXT NOT NULL,
            category_l2 TEXT NOT NULL,
            date TEXT NOT NULL,
            note TEXT DEFAULT '',
            created_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
            kind TEXT NOT NULL DEFAULT 'expense'
        );

        CREATE INDEX IF NOT EXISTS idx_expenses_date ON expenses(date);
        CREATE INDEX IF NOT EXISTS idx_expenses_category_l1 ON expenses(category_l1);"

    )?;

    // 旧库迁移:新增按分存储列,并把历史金额按分回填(幂等:已回填的行 amount_cents 非 0,跳过)
    let _ = conn.execute(
        "ALTER TABLE expenses ADD COLUMN amount_cents INTEGER NOT NULL DEFAULT 0",
        [],
    );
    let _ = conn.execute(
        "UPDATE expenses SET amount_cents = ROUND(amount * 100) WHERE amount_cents = 0 AND amount != 0",
        [],
    );
    // 旧库迁移:新增收支类型列(旧数据全部视为支出)
    let _ = conn.execute(
        "ALTER TABLE expenses ADD COLUMN kind TEXT NOT NULL DEFAULT 'expense'",
        [],
    );

    conn.execute_batch(
        "

        CREATE TABLE IF NOT EXISTS categories (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            category_l1 TEXT NOT NULL,
            category_l2 TEXT NOT NULL,
            sort INTEGER NOT NULL DEFAULT 0,
            is_default INTEGER NOT NULL DEFAULT 0,
            kind TEXT NOT NULL DEFAULT 'expense'
        );

        CREATE INDEX IF NOT EXISTS idx_categories_l1 ON categories(category_l1);"
    )?;

    // 旧库迁移:补充 is_default 列(列已存在时报错,忽略即可)
    let _ = conn.execute(
        "ALTER TABLE categories ADD COLUMN is_default INTEGER NOT NULL DEFAULT 0",
        [],
    );
    // 旧库迁移:分类类型(旧分类全部视为支出)
    let _ = conn.execute(
        "ALTER TABLE categories ADD COLUMN kind TEXT NOT NULL DEFAULT 'expense'",
        [],
    );
    // 旧库迁移:分类图标
    let _ = conn.execute(
        "ALTER TABLE categories ADD COLUMN icon TEXT NOT NULL DEFAULT ''",
        [],
    );

    // 分类表为空时，用默认分类体系初始化（之后用户可在界面里自定义）
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM categories", [], |row| row.get(0))?;
    if count == 0 {
        for (sort, (l1, subs)) in DEFAULT_CATEGORIES.iter().enumerate() {
            for l2 in *subs {
                conn.execute(
                    "INSERT INTO categories (category_l1, category_l2, sort, is_default, kind) VALUES (?1, ?2, ?3, 1, 'expense')",
                    params![l1, l2, sort as i64],
                )?;
            }
        }
    }

    // 收入分类为空时,用默认收入体系初始化
    let income_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM categories WHERE kind = 'income'",
        [],
        |row| row.get(0),
    )?;
    if income_count == 0 {
        for (sort, (l1, subs)) in DEFAULT_INCOME_CATEGORIES.iter().enumerate() {
            for l2 in *subs {
                conn.execute(
                    "INSERT INTO categories (category_l1, category_l2, sort, is_default, kind) VALUES (?1, ?2, ?3, 1, 'income')",
                    params![l1, l2, sort as i64],
                )?;
            }
        }
    }

    // 老库补齐:新增的默认分类不存在时自动插入;已存在的强制标记为默认(受保护)
    for (kind, l1, l2) in DEFAULT_ADDITIONS {
        let exists: i64 = conn.query_row(
            "SELECT COUNT(*) FROM categories WHERE category_l1 = ?1 AND category_l2 = ?2 AND kind = ?3",
            params![l1, l2, kind],
            |r| r.get(0),
        )?;
        if exists == 0 {
            let _ = conn.execute(
                "INSERT INTO categories (category_l1, category_l2, sort, is_default, kind)
                 VALUES (?1, ?2, (SELECT sort FROM categories WHERE category_l1 = ?1 AND kind = ?3 LIMIT 1), 1, ?3)",
                params![l1, l2, kind],
            );
        } else {
            let _ = conn.execute(
                "UPDATE categories SET is_default = 1 WHERE category_l1 = ?1 AND category_l2 = ?2 AND kind = ?3",
                params![l1, l2, kind],
            );
        }
    }

    // 旧库迁移:给默认分类打标(有标记后跳过;默认分类受保护,不会被删光)
    let marked: i64 = conn.query_row(
        "SELECT COUNT(*) FROM categories WHERE is_default = 1",
        [],
        |row| row.get(0),
    )?;
    if marked == 0 {
        for (l1, subs) in DEFAULT_CATEGORIES.iter() {
            for l2 in *subs {
                let _ = conn.execute(
                    "UPDATE categories SET is_default = 1
                     WHERE category_l1 = ?1 AND category_l2 = ?2 AND kind = 'expense'",
                    params![l1, l2],
                );
            }
        }
    }
    Ok(())
}

/// 默认分类体系（仅用于首次初始化分类表）
pub const DEFAULT_CATEGORIES: &[(&str, &[&str])] = &[
    ("🍽️ 餐饮", &["早餐", "午餐", "晚餐", "零食", "饮品", "聚餐", "外卖"]),
    ("🚗 交通", &["公交地铁", "打车", "加油充电", "停车费", "火车票", "飞机票", "汽车保养"]),
    ("🛒 购物", &["日用品", "服饰鞋帽", "数码电子", "家居家具", "美妆护肤", "宠物用品", "零食"]),
    ("🏠 住房", &["房租", "水电燃气", "物业费", "维修装修", "宽带网费", "手机话费"]),
    ("🎮 娱乐", &["电影演出", "游戏充值", "运动健身", "旅游出行", "KTV/酒吧", "订阅会员"]),
    ("💊 医疗", &["门诊看病", "药品购买", "体检", "牙科眼科", "住院"]),
    ("📚 教育", &["书籍", "课程培训", "考试报名", "文具用品", "学费"]),
    ("🎁 人情", &["送礼", "请客吃饭", "红包", "婚礼份子", "慈善捐款"]),
    ("👶 育儿", &["奶粉尿布", "玩具", "托育幼儿园", "兴趣班"]),
    ("📦 其他", &["快递运费", "金融服务费", "其他杂项"]),
];

/// 默认收入分类体系
pub const DEFAULT_INCOME_CATEGORIES: &[(&str, &[&str])] = &[
    ("💼 工资", &["月薪", "奖金", "补贴"]),
    ("🧩 兼职", &["兼职", "副业"]),
    ("📈 理财", &["利息", "股票基金", "其他收益"]),
    ("🎁 人情", &["红包", "礼金"]),
    ("↩️ 其他", &["退款", "报销", "其他", "生活费"]),
];

/// 后续新增的默认分类(老库自动补齐,标记为默认受保护)
const DEFAULT_ADDITIONS: &[(&str, &str, &str)] = &[
    ("expense", "📚 教育", "学费"),
    ("expense", "🛒 购物", "零食"),
    ("income", "↩️ 其他", "生活费"),
];

pub fn query_categories(conn: &Connection, kind: &str) -> SqliteResult<Vec<CategoryGroup>> {
    let mut stmt = conn.prepare(
        "SELECT category_l1, category_l2, is_default, icon FROM categories WHERE kind = ?1 ORDER BY sort, id",
    )?;
    let rows = stmt.query_map(params![kind], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, i64>(2)? != 0,
            row.get::<_, String>(3)?,
        ))
    })?;

    let mut groups: Vec<CategoryGroup> = Vec::new();
    for row in rows {
        let (l1, l2, is_default, icon) = row?;
        match groups.last_mut() {
            Some(g) if g.l1 == l1 => g.l2.push(CategoryL2 { name: l2, is_default, icon }),
            _ => groups.push(CategoryGroup {
                l1,
                l2: vec![CategoryL2 { name: l2, is_default, icon }],
            }),
        }
    }
    Ok(groups)
}

pub fn add_category_l1(
    conn: &Connection,
    kind: &str,
    l1: &str,
    icon: &str,
) -> Result<String, String> {
    let exists: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM categories WHERE category_l1 = ?1 AND kind = ?2",
            params![l1, kind],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if exists > 0 {
        return Err(format!("一级分类「{}」已存在", l1));
    }
    let next_sort: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(sort), -1) + 1 FROM categories WHERE kind = ?1",
            params![kind],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO categories (category_l1, category_l2, sort, kind, icon) VALUES (?1, '其他', ?2, ?3, ?4)",
        params![l1, next_sort, kind, icon],
    )
    .map_err(|e| e.to_string())?;
    Ok(format!("已添加一级分类「{}」（自动附带一个「其他」小类）", l1))
}

pub fn add_category_l2(
    conn: &Connection,
    kind: &str,
    l1: &str,
    l2: &str,
    icon: &str,
) -> Result<String, String> {
    let l1_exists: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM categories WHERE category_l1 = ?1 AND kind = ?2",
            params![l1, kind],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if l1_exists == 0 {
        return Err(format!("一级分类「{}」不存在", l1));
    }
    let dup: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM categories WHERE category_l1 = ?1 AND category_l2 = ?2 AND kind = ?3",
            params![l1, l2, kind],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if dup > 0 {
        return Err(format!("二级分类「{}/{}」已存在", l1, l2));
    }
    conn.execute(
        "INSERT INTO categories (category_l1, category_l2, sort, kind, icon)
         VALUES (?1, ?2, (SELECT sort FROM categories WHERE category_l1 = ?1 AND kind = ?3 LIMIT 1), ?3, ?4)",
        params![l1, l2, kind, icon],
    )
    .map_err(|e| e.to_string())?;
    Ok(format!("已添加二级分类「{}/{}」", l1, l2))
}

pub fn rename_category_l1(
    conn: &mut Connection,
    kind: &str,
    old_l1: &str,
    new_l1: &str,
) -> Result<String, String> {
    let old_exists: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM categories WHERE category_l1 = ?1 AND kind = ?2",
            params![old_l1, kind],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if old_exists == 0 {
        return Err(format!("一级分类「{}」不存在", old_l1));
    }
    let is_default: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM categories WHERE category_l1 = ?1 AND is_default = 1 AND kind = ?2",
            params![old_l1, kind],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if is_default > 0 {
        return Err("默认一级分类不可修改".to_string());
    }
    let dup: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM categories WHERE category_l1 = ?1 AND kind = ?2",
            params![new_l1, kind],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if dup > 0 {
        return Err(format!("一级分类「{}」已存在", new_l1));
    }
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    tx.execute(
        "UPDATE categories SET category_l1 = ?1 WHERE category_l1 = ?2 AND kind = ?3",
        params![new_l1, old_l1, kind],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "UPDATE expenses SET category_l1 = ?1 WHERE category_l1 = ?2 AND kind = ?3",
        params![new_l1, old_l1, kind],
    )
    .map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(format!("已重命名：「{}」→「{}」（相关账单已同步更新）", old_l1, new_l1))
}

pub fn rename_category_l2(
    conn: &mut Connection,
    kind: &str,
    l1: &str,
    old_l2: &str,
    new_l2: &str,
) -> Result<String, String> {
    let old_exists: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM categories WHERE category_l1 = ?1 AND category_l2 = ?2 AND kind = ?3",
            params![l1, old_l2, kind],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if old_exists == 0 {
        return Err(format!("二级分类「{}/{}」不存在", l1, old_l2));
    }
    let is_default: i64 = conn
        .query_row(
            "SELECT is_default FROM categories WHERE category_l1 = ?1 AND category_l2 = ?2 AND kind = ?3",
            params![l1, old_l2, kind],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if is_default != 0 {
        return Err("默认二级分类不可修改".to_string());
    }
    let dup: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM categories WHERE category_l1 = ?1 AND category_l2 = ?2 AND kind = ?3",
            params![l1, new_l2, kind],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if dup > 0 {
        return Err(format!("二级分类「{}/{}」已存在", l1, new_l2));
    }
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    tx.execute(
        "UPDATE categories SET category_l2 = ?1 WHERE category_l1 = ?2 AND category_l2 = ?3 AND kind = ?4",
        params![new_l2, l1, old_l2, kind],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "UPDATE expenses SET category_l2 = ?1 WHERE category_l1 = ?2 AND category_l2 = ?3 AND kind = ?4",
        params![new_l2, l1, old_l2, kind],
    )
    .map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(format!("已重命名：「{}/{}」→「{}/{}」（相关账单已同步更新）", l1, old_l2, l1, new_l2))
}

pub fn delete_category_l1(conn: &Connection, kind: &str, l1: &str) -> Result<String, String> {
    let has_default: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM categories WHERE category_l1 = ?1 AND is_default = 1 AND kind = ?2",
            params![l1, kind],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if has_default > 0 {
        return Err("默认一级分类不可删除（其下包含默认二级分类）".to_string());
    }
    let used: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM expenses WHERE category_l1 = ?1 AND kind = ?2",
            params![l1, kind],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if used > 0 {
        return Err(format!("「{}」下还有 {} 笔账单，不能删除。请先把这些账单改到其他分类", l1, used));
    }
    let total: i64 = conn
        .query_row(
            "SELECT COUNT(DISTINCT category_l1) FROM categories WHERE kind = ?1",
            params![kind],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if total <= 1 {
        return Err("至少需要保留一个一级分类".to_string());
    }
    conn.execute(
        "DELETE FROM categories WHERE category_l1 = ?1 AND kind = ?2",
        params![l1, kind],
    )
    .map_err(|e| e.to_string())?;
    Ok(format!("已删除一级分类「{}」", l1))
}

pub fn delete_category_l2(conn: &Connection, kind: &str, l1: &str, l2: &str) -> Result<String, String> {
    let is_default: i64 = conn
        .query_row(
            "SELECT is_default FROM categories WHERE category_l1 = ?1 AND category_l2 = ?2 AND kind = ?3",
            params![l1, l2, kind],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if is_default != 0 {
        return Err("默认二级分类不可删除".to_string());
    }
    let used: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM expenses WHERE category_l1 = ?1 AND category_l2 = ?2 AND kind = ?3",
            params![l1, l2, kind],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if used > 0 {
        return Err(format!("「{}/{}」下还有 {} 笔账单，不能删除。请先把这些账单改到其他分类", l1, l2, used));
    }
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM categories WHERE category_l1 = ?1 AND kind = ?2",
            params![l1, kind],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if count <= 1 {
        return Err(format!("「{}」下至少需要保留一个二级分类", l1));
    }
    conn.execute(
        "DELETE FROM categories WHERE category_l1 = ?1 AND category_l2 = ?2 AND kind = ?3",
        params![l1, l2, kind],
    )
    .map_err(|e| e.to_string())?;
    Ok(format!("已删除二级分类「{}/{}」", l1, l2))
}

pub fn insert_expense(
    conn: &Connection,
    amount_cents: i64,
    kind: &str,
    category_l1: &str,
    category_l2: &str,
    date: &str,
    note: &str,
) -> SqliteResult<String> {
    // amount 列仅作兼容保留(旧库该列是 NOT NULL),实际记账以 amount_cents(分)为准
    conn.execute(
        "INSERT INTO expenses (amount, amount_cents, kind, category_l1, category_l2, date, note) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            amount_cents as f64 / 100.0,
            amount_cents,
            kind,
            category_l1,
            category_l2,
            date,
            note
        ],
    )?;
    let amount = amount_cents as f64 / 100.0;
    Ok(format!("成功记录：{} 元 - {}/{}", amount, category_l1, category_l2))
}

pub fn update_expense(
    conn: &Connection,
    id: i64,
    amount_cents: i64,
    kind: &str,
    category_l1: &str,
    category_l2: &str,
    date: &str,
    note: &str,
) -> SqliteResult<()> {
    let rows = conn.execute(
        "UPDATE expenses SET amount_cents = ?1, kind = ?2, category_l1 = ?3, category_l2 = ?4, date = ?5, note = ?6 WHERE id = ?7",
        params![amount_cents, kind, category_l1, category_l2, date, note, id],
    )?;
    if rows == 0 {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }
    Ok(())
}

pub fn delete_expense(conn: &Connection, id: i64) -> SqliteResult<()> {
    let rows = conn.execute("DELETE FROM expenses WHERE id = ?1", params![id])?;
    if rows == 0 {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }
    Ok(())
}

pub fn query_expenses(conn: &Connection, month: Option<&str>) -> SqliteResult<Vec<Expense>> {
    query_expenses_filtered(conn, month, None, None, None)
}

/// 通用筛选查询:月份 + 具体日期 + 一级分类 + 关键词(分类/备注/日期/金额模糊匹配)
pub fn query_expenses_filtered(
    conn: &Connection,
    month: Option<&str>,
    category_l1: Option<&str>,
    keyword: Option<&str>,
    date: Option<&str>,
) -> SqliteResult<Vec<Expense>> {
    let mut sql = String::from(
        "SELECT id, amount_cents, category_l1, category_l2, date, note, created_at, kind
         FROM expenses WHERE 1=1",
    );
    let mut params_vec: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    if let Some(m) = month {
        sql.push_str(" AND strftime('%Y-%m', date) = ?");
        params_vec.push(Box::new(m.to_string()));
    }
    if let Some(d) = date {
        if !d.trim().is_empty() {
            sql.push_str(" AND date = ?");
            params_vec.push(Box::new(d.to_string()));
        }
    }
    if let Some(c) = category_l1 {
        if !c.trim().is_empty() {
            sql.push_str(" AND category_l1 = ?");
            params_vec.push(Box::new(c.to_string()));
        }
    }
    if let Some(k) = keyword {
        let k = k.trim();
        if !k.is_empty() {
            sql.push_str(
                " AND (category_l1 LIKE ? OR category_l2 LIKE ? OR note LIKE ? OR date LIKE ? OR CAST(amount_cents AS TEXT) LIKE ?)",
            );
            let pattern = format!("%{}%", k);
            for _ in 0..5 {
                params_vec.push(Box::new(pattern.clone()));
            }
        }
    }
    sql.push_str(" ORDER BY date DESC, id DESC");

    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(
        rusqlite::params_from_iter(params_vec.iter().map(|b| b.as_ref())),
        row_to_expense,
    )?;

    let mut expenses = Vec::new();
    for row in rows {
        expenses.push(row?);
    }
    Ok(expenses)
}

pub fn calc_monthly_stats(
    conn: &Connection,
    month: &str,
    date: Option<&str>,
) -> SqliteResult<MonthlyStats> {
    let (income_cents, expense_cents, count): (i64, i64, i64) = if let Some(d) = date {
        conn.query_row(
            "SELECT
                COALESCE(SUM(CASE WHEN kind = 'income' THEN amount_cents ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN kind = 'expense' THEN amount_cents ELSE 0 END), 0),
                COUNT(*)
             FROM expenses WHERE date = ?1",
            params![d],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?
    } else {
        conn.query_row(
            "SELECT
                COALESCE(SUM(CASE WHEN kind = 'income' THEN amount_cents ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN kind = 'expense' THEN amount_cents ELSE 0 END), 0),
                COUNT(*)
             FROM expenses WHERE strftime('%Y-%m', date) = ?1",
            params![month],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?
    };
    let income = income_cents as f64 / 100.0;
    let total = expense_cents as f64 / 100.0;
    let balance = income - total;

    // 净资产:全部历史 收入-支出
    let net_cents: i64 = conn.query_row(
        "SELECT COALESCE(SUM(CASE WHEN kind = 'income' THEN amount_cents ELSE -amount_cents END), 0)
         FROM expenses",
        [],
        |row| row.get(0),
    )?;
    let net_worth = net_cents as f64 / 100.0;

    // 按天查询时 days_in_month=1(日均=当日支出);按月查询时计算当月天数与已过天数
    let days_in_month = if date.is_some() {
        1
    } else {
        let parts: Vec<&str> = month.split('-').collect();
        if parts.len() == 2 {
            let year: i32 = parts[0].parse().unwrap_or(2026);
            let m: u32 = parts[1].parse().unwrap_or(1);
            match m {
                1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
                4 | 6 | 9 | 11 => 30,
                2 => {
                    if (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0) {
                        29
                    } else {
                        28
                    }
                }
                _ => 30,
            }
        } else {
            30
        }
    };

    let elapsed_days = if date.is_some() {
        1
    } else {
        let today: i64 = chrono::Local::now().format("%d").to_string().parse().unwrap_or(1);
        std::cmp::min(today, days_in_month)
    };

    let avg_daily = if elapsed_days > 0 {
        (total / elapsed_days as f64 * 100.0).round() / 100.0
    } else {
        0.0
    };

    Ok(MonthlyStats {
        total: (total * 100.0).round() / 100.0,
        income: (income * 100.0).round() / 100.0,
        balance: (balance * 100.0).round() / 100.0,
        net_worth: (net_worth * 100.0).round() / 100.0,
        count,
        avg_daily,
        days_in_month,
    })
}

/// 最近 N 个月的月度支出合计(金额单位:元;无记录的月份不会出现)
pub fn query_monthly_trend(conn: &Connection, months: i64) -> SqliteResult<Vec<TrendPoint>> {
    let modifier = format!("-{} months", months - 1);
    let mut stmt = conn.prepare(
        "SELECT strftime('%Y-%m', date) AS m,
                COALESCE(SUM(CASE WHEN kind = 'expense' THEN amount_cents ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN kind = 'income' THEN amount_cents ELSE 0 END), 0)
         FROM expenses
         WHERE date >= date('now', 'localtime', ?1, 'start of month')
         GROUP BY m ORDER BY m",
    )?;

    let rows = stmt.query_map(params![modifier], |row| {
        Ok(TrendPoint {
            month: row.get(0)?,
            total: row.get::<_, i64>(1)? as f64 / 100.0,
            income: row.get::<_, i64>(2)? as f64 / 100.0,
        })
    })?;

    let mut points = Vec::new();
    for row in rows {
        points.push(row?);
    }
    Ok(points)
}

/// 年度收支汇总 + 净资产
pub fn calc_yearly_stats(conn: &Connection, year: &str) -> SqliteResult<YearlyStats> {
    let (income_cents, expense_cents, count): (i64, i64, i64) = conn.query_row(
        "SELECT
            COALESCE(SUM(CASE WHEN kind = 'income' THEN amount_cents ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN kind = 'expense' THEN amount_cents ELSE 0 END), 0),
            COUNT(*)
         FROM expenses WHERE strftime('%Y', date) = ?1",
        params![year],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;
    let net_cents: i64 = conn.query_row(
        "SELECT COALESCE(SUM(CASE WHEN kind = 'income' THEN amount_cents ELSE -amount_cents END), 0)
         FROM expenses",
        [],
        |row| row.get(0),
    )?;
    let income = income_cents as f64 / 100.0;
    let total = expense_cents as f64 / 100.0;
    Ok(YearlyStats {
        total: (total * 100.0).round() / 100.0,
        income: (income * 100.0).round() / 100.0,
        balance: ((income - total) * 100.0).round() / 100.0,
        net_worth: ((net_cents as f64 / 100.0) * 100.0).round() / 100.0,
        count,
    })
}

/// 最近 N 年的年度支出合计(金额单位:元)
pub fn query_yearly_trend(conn: &Connection, years: i64) -> SqliteResult<Vec<TrendPoint>> {
    let current_year: i64 = chrono::Local::now()
        .format("%Y")
        .to_string()
        .parse()
        .unwrap_or(2026);
    let start_year = (current_year - years + 1).to_string();
    let mut stmt = conn.prepare(
        "SELECT strftime('%Y', date) AS y,
                COALESCE(SUM(CASE WHEN kind = 'expense' THEN amount_cents ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN kind = 'income' THEN amount_cents ELSE 0 END), 0)
         FROM expenses
         WHERE strftime('%Y', date) >= ?1
         GROUP BY y ORDER BY y",
    )?;
    let rows = stmt.query_map(params![start_year], |row| {
        Ok(TrendPoint {
            month: row.get(0)?,
            total: row.get::<_, i64>(1)? as f64 / 100.0,
            income: row.get::<_, i64>(2)? as f64 / 100.0,
        })
    })?;
    let mut points = Vec::new();
    for row in rows {
        points.push(row?);
    }
    Ok(points)
}

/// 净资产走势(累计收入-支出,含窗口期之前的全部历史)
pub fn query_net_worth_trend(conn: &Connection, months: i64) -> SqliteResult<Vec<NetWorthPoint>> {
    let modifier = format!("-{} months", months - 1);
    let mut stmt = conn.prepare(
        "WITH base AS (
            SELECT COALESCE(SUM(CASE WHEN kind = 'income' THEN amount_cents ELSE -amount_cents END), 0) AS b
            FROM expenses WHERE date < date('now', 'localtime', ?1, 'start of month')
         ),
         monthly AS (
            SELECT strftime('%Y-%m', date) AS m,
                   COALESCE(SUM(CASE WHEN kind = 'income' THEN amount_cents ELSE -amount_cents END), 0) AS net
            FROM expenses
            WHERE date >= date('now', 'localtime', ?1, 'start of month')
            GROUP BY m
         )
         SELECT m, (SELECT b FROM base) + SUM(net) OVER (ORDER BY m) AS cum
         FROM monthly ORDER BY m",
    )?;
    let rows = stmt.query_map(params![modifier], |row| {
        Ok(NetWorthPoint {
            month: row.get(0)?,
            net: row.get::<_, i64>(1)? as f64 / 100.0,
        })
    })?;
    let mut points = Vec::new();
    for row in rows {
        points.push(row?);
    }
    Ok(points)
}

/// 某月每日支出合计
pub fn query_daily_trend(conn: &Connection, month: &str) -> SqliteResult<Vec<DayPoint>> {
    let mut stmt = conn.prepare(
        "SELECT strftime('%d', date) AS d, COALESCE(SUM(amount_cents), 0)
         FROM expenses
         WHERE strftime('%Y-%m', date) = ?1 AND kind = 'expense'
         GROUP BY d ORDER BY d",
    )?;
    let rows = stmt.query_map(params![month], |row| {
        Ok(DayPoint {
            day: row.get(0)?,
            total: row.get::<_, i64>(1)? as f64 / 100.0,
        })
    })?;
    let mut points = Vec::new();
    for row in rows {
        points.push(row?);
    }
    Ok(points)
}

/// 年度分类统计(支出)
pub fn calc_category_stats_year(conn: &Connection, year: &str) -> SqliteResult<Vec<CategoryStat>> {
    let total_cents: i64 = conn.query_row(
        "SELECT COALESCE(SUM(amount_cents), 0) FROM expenses
         WHERE strftime('%Y', date) = ?1 AND kind = 'expense'",
        params![year],
        |row| row.get(0),
    )?;
    let total = total_cents as f64 / 100.0;

    let mut stmt = conn.prepare(
        "SELECT category_l1, COALESCE(SUM(amount_cents), 0), COUNT(*)
         FROM expenses WHERE strftime('%Y', date) = ?1 AND kind = 'expense'
         GROUP BY category_l1 ORDER BY SUM(amount_cents) DESC",
    )?;

    let rows = stmt.query_map(params![year], |row| {
        let cat_total = row.get::<_, i64>(1)? as f64 / 100.0;
        let percentage = if total > 0.0 {
            (cat_total / total * 10000.0).round() / 100.0
        } else {
            0.0
        };
        Ok(CategoryStat {
            category_l1: row.get(0)?,
            total: (cat_total * 100.0).round() / 100.0,
            percentage,
            count: row.get(2)?,
        })
    })?;

    let mut stats = Vec::new();
    for row in rows {
        stats.push(row?);
    }
    Ok(stats)
}

pub fn calc_category_stats(
    conn: &Connection,
    month: &str,
    date: Option<&str>,
) -> SqliteResult<Vec<CategoryStat>> {
    let (where_sql, where_param): (&str, String) = if let Some(d) = date {
        ("date = ?1", d.to_string())
    } else {
        ("strftime('%Y-%m', date) = ?1", month.to_string())
    };
    let total_cents: i64 = conn.query_row(
        &format!(
            "SELECT COALESCE(SUM(amount_cents), 0) FROM expenses
             WHERE {} AND kind = 'expense'",
            where_sql
        ),
        params![where_param],
        |row| row.get(0),
    )?;
    let total = total_cents as f64 / 100.0;

    let mut stmt = conn.prepare(&format!(
        "SELECT category_l1, COALESCE(SUM(amount_cents), 0), COUNT(*)
         FROM expenses WHERE {} AND kind = 'expense'
         GROUP BY category_l1 ORDER BY SUM(amount_cents) DESC",
        where_sql
    ))?;

    let rows = stmt.query_map(params![where_param], |row| {
        let cat_total = row.get::<_, i64>(1)? as f64 / 100.0;
        let percentage = if total > 0.0 {
            (cat_total / total * 10000.0).round() / 100.0
        } else {
            0.0
        };
        Ok(CategoryStat {
            category_l1: row.get(0)?,
            total: (cat_total * 100.0).round() / 100.0,
            percentage,
            count: row.get(2)?,
        })
    })?;

    let mut stats = Vec::new();
    for row in rows {
        stats.push(row?);
    }
    Ok(stats)
}

/// 分类排序请求体:一个一级分类及其二级分类的完整顺序
#[derive(Debug, Serialize, Deserialize)]
pub struct GroupOrder {
    pub l1: String,
    pub l2: Vec<String>,
}

/// 按给定顺序重排分类(一级分类用 i*1000 的"段",二级在其段内用索引,互不冲突)
pub fn reorder_categories(
    conn: &Connection,
    kind: &str,
    ordered: &[GroupOrder],
) -> Result<String, String> {
    for (i, g) in ordered.iter().enumerate() {
        let band = (i as i64) * 1000;
        for (j, l2) in g.l2.iter().enumerate() {
            conn.execute(
                "UPDATE categories SET sort = ?1 WHERE category_l1 = ?2 AND category_l2 = ?3 AND kind = ?4",
                params![band + j as i64, g.l1, l2, kind],
            )
            .map_err(|e| e.to_string())?;
        }
    }
    Ok("排序已保存".to_string())
}

/// 判断一条记录是否已存在(导入去重用)
pub fn expense_exists(
    conn: &Connection,
    amount_cents: i64,
    kind: &str,
    l1: &str,
    l2: &str,
    date: &str,
    note: &str,
) -> SqliteResult<bool> {
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM expenses
         WHERE amount_cents = ?1 AND kind = ?2 AND category_l1 = ?3 AND category_l2 = ?4 AND date = ?5 AND note = ?6",
        params![amount_cents, kind, l1, l2, date, note],
        |r| r.get(0),
    )?;
    Ok(n > 0)
}

pub fn export_to_csv(
    conn: &Connection,
    month: Option<&str>,
    category_l1: Option<&str>,
    keyword: Option<&str>,
) -> SqliteResult<String> {
    let expenses = query_expenses_filtered(conn, month, category_l1, keyword, None)?;

    let mut csv = String::from("ID,金额(元),一级分类,二级分类,日期,备注,记录时间,类型\n");
    for e in &expenses {
        let kind_label = if e.kind == "income" { "收入" } else { "支出" };
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{}\n",
            e.id, e.amount, e.category_l1, e.category_l2, e.date, e.note, e.created_at, kind_label
        ));
    }

    Ok(csv)
}

pub fn export_to_xlsx(
    conn: &Connection,
    month: Option<&str>,
    category_l1: Option<&str>,
    keyword: Option<&str>,
) -> Result<Vec<u8>, String> {
    use rust_xlsxwriter::{Format, Workbook};

    let expenses =
        query_expenses_filtered(conn, month, category_l1, keyword, None).map_err(|e| e.to_string())?;

    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();

    let header_format = Format::new().set_bold();
    let headers = ["ID", "金额(元)", "一级分类", "二级分类", "日期", "备注", "记录时间", "类型"];
    for (col, h) in headers.iter().enumerate() {
        worksheet
            .write_string_with_format(0, col as u16, *h, &header_format)
            .map_err(|e| e.to_string())?;
    }
    worksheet.set_column_width(2, 18).map_err(|e| e.to_string())?;
    worksheet.set_column_width(3, 18).map_err(|e| e.to_string())?;
    worksheet.set_column_width(4, 14).map_err(|e| e.to_string())?;
    worksheet.set_column_width(6, 22).map_err(|e| e.to_string())?;

    for (i, e) in expenses.iter().enumerate() {
        let row = (i + 1) as u32;
        worksheet.write_number(row, 0, e.id as f64).map_err(|e| e.to_string())?;
        worksheet.write_number(row, 1, e.amount).map_err(|e| e.to_string())?;
        worksheet.write_string(row, 2, &e.category_l1).map_err(|e| e.to_string())?;
        worksheet.write_string(row, 3, &e.category_l2).map_err(|e| e.to_string())?;
        worksheet.write_string(row, 4, &e.date).map_err(|e| e.to_string())?;
        worksheet.write_string(row, 5, &e.note).map_err(|e| e.to_string())?;
        worksheet.write_string(row, 6, &e.created_at).map_err(|e| e.to_string())?;
        let kind_label = if e.kind == "income" { "收入" } else { "支出" };
        worksheet.write_string(row, 7, kind_label).map_err(|e| e.to_string())?;
    }

    workbook.save_to_buffer().map_err(|e| e.to_string())
}

fn row_to_expense(row: &rusqlite::Row) -> SqliteResult<Expense> {
    Ok(Expense {
        id: row.get(0)?,
        amount: row.get::<_, i64>(1)? as f64 / 100.0,
        category_l1: row.get(2)?,
        category_l2: row.get(3)?,
        date: row.get(4)?,
        note: row.get(5)?,
        created_at: row.get(6)?,
        kind: row.get(7)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_conn() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        init_tables(&conn).unwrap();
        conn
    }

    fn add(conn: &Connection, amount: f64, l1: &str, l2: &str, date: &str, note: &str) {
        insert_expense(
            conn,
            (amount * 100.0).round() as i64,
            "expense",
            l1,
            l2,
            date,
            note,
        )
        .unwrap();
    }

    #[test]
    fn income_records_and_balance() {
        let conn = test_conn();
        add(&conn, 30.0, "🍽️ 餐饮", "午餐", "2026-08-01", "");
        insert_expense(&conn, 10000, "income", "📦 其他", "其他杂项", "2026-08-05", "工资").unwrap();

        let stats = calc_monthly_stats(&conn, "2026-08", None).unwrap();
        assert_eq!(stats.total, 30.0);
        assert_eq!(stats.income, 100.0);
        assert_eq!(stats.balance, 70.0);

        // 分类统计与趋势只算支出
        let cats = calc_category_stats(&conn, "2026-08", None).unwrap();
        assert_eq!(cats.len(), 1);
        assert_eq!(cats[0].total, 30.0);
        let trend = query_monthly_trend(&conn, 6).unwrap();
        assert!(trend.iter().all(|t| t.total == 30.0));

        let list = query_expenses(&conn, Some("2026-08")).unwrap();
        assert_eq!(list.len(), 2);
        assert!(list.iter().any(|e| e.kind == "income" && e.amount == 100.0));
    }

    #[test]
    fn seed_default_categories() {
        let conn = test_conn();
        let groups = query_categories(&conn, "expense").unwrap();
        assert_eq!(groups.len(), 10);
        assert_eq!(groups[0].l1, "🍽️ 餐饮");
        assert_eq!(groups[0].l2.len(), 7);
        // 收入分类独立体系
        let income_groups = query_categories(&conn, "income").unwrap();
        assert_eq!(income_groups.len(), 5);
        assert_eq!(income_groups[0].l1, "💼 工资");
        assert!(income_groups.iter().all(|g| g.l2.iter().all(|x| x.is_default)));
        // 新增默认分类
        let edu = groups.iter().find(|g| g.l1 == "📚 教育").unwrap();
        assert!(edu.l2.iter().any(|x| x.name == "学费" && x.is_default));
        let shop = groups.iter().find(|g| g.l1 == "🛒 购物").unwrap();
        assert!(shop.l2.iter().any(|x| x.name == "零食" && x.is_default));
        let income_other = income_groups.iter().find(|g| g.l1 == "↩️ 其他").unwrap();
        assert!(income_other.l2.iter().any(|x| x.name == "生活费" && x.is_default));
    }

    #[test]
    fn migration_readds_new_defaults() {
        // 老库模拟:删掉新增的默认分类后,init_tables 应自动补回
        let conn = test_conn();
        conn.execute(
            "DELETE FROM categories WHERE category_l1 = '📚 教育' AND category_l2 = '学费' AND kind = 'expense'",
            [],
        )
        .unwrap();
        init_tables(&conn).unwrap();
        let groups = query_categories(&conn, "expense").unwrap();
        let edu = groups.iter().find(|g| g.l1 == "📚 教育").unwrap();
        assert!(edu.l2.iter().any(|x| x.name == "学费" && x.is_default));

        // 用户自建的同名分类(未受保护)也会被强制标记为默认
        conn.execute(
            "UPDATE categories SET is_default = 0 WHERE category_l1 = '📚 教育' AND category_l2 = '学费' AND kind = 'expense'",
            [],
        )
        .unwrap();
        init_tables(&conn).unwrap();
        let groups = query_categories(&conn, "expense").unwrap();
        let edu = groups.iter().find(|g| g.l1 == "📚 教育").unwrap();
        assert!(edu.l2.iter().any(|x| x.name == "学费" && x.is_default));
    }

    #[test]
    fn insert_query_update_delete_roundtrip() {
        let conn = test_conn();
        add(&conn, 12.5, "🍽️ 餐饮", "午餐", "2026-08-14", "测试");
        let list = query_expenses(&conn, Some("2026-08")).unwrap();
        assert_eq!(list.len(), 1);
        let id = list[0].id;
        assert_eq!(list[0].amount, 12.5);

        update_expense(&conn, id, 2000, "expense", "🚗 交通", "打车", "2026-08-14", "改").unwrap();
        let list = query_expenses(&conn, Some("2026-08")).unwrap();
        assert_eq!(list[0].amount, 20.0);
        assert_eq!(list[0].category_l1, "🚗 交通");

        delete_expense(&conn, id).unwrap();
        assert_eq!(query_expenses(&conn, Some("2026-08")).unwrap().len(), 0);
    }

    #[test]
    fn update_missing_id_errors() {
        let conn = test_conn();
        assert!(update_expense(&conn, 999, 100, "expense", "🍽️ 餐饮", "午餐", "2026-08-14", "").is_err());
    }

    #[test]
    fn delete_missing_id_errors() {
        let conn = test_conn();
        assert!(delete_expense(&conn, 999).is_err());
    }

    #[test]
    fn monthly_stats_aggregate() {
        let conn = test_conn();
        add(&conn, 10.0, "🍽️ 餐饮", "午餐", "2026-08-01", "");
        add(&conn, 20.0, "🚗 交通", "打车", "2026-08-10", "");
        add(&conn, 5.0, "🍽️ 餐饮", "零食", "2026-07-01", "");
        let stats = calc_monthly_stats(&conn, "2026-08", None).unwrap();
        assert_eq!(stats.total, 30.0);
        assert_eq!(stats.count, 2);
        assert_eq!(stats.days_in_month, 31);
    }

    #[test]
    fn category_stats_aggregate() {
        let conn = test_conn();
        add(&conn, 10.0, "🍽️ 餐饮", "午餐", "2026-08-01", "");
        add(&conn, 30.0, "🚗 交通", "打车", "2026-08-10", "");
        let stats = calc_category_stats(&conn, "2026-08", None).unwrap();
        assert_eq!(stats.len(), 2);
        assert_eq!(stats[0].category_l1, "🚗 交通");
        assert_eq!(stats[0].percentage, 75.0);
    }

    #[test]
    fn category_add_rename_delete_guards() {
        let mut conn = test_conn();
        add_category_l1(&conn, "expense", "🐱 宠物", "").unwrap();

        // 重名报错
        assert!(add_category_l1(&conn, "expense", "🍽️ 餐饮", "").is_err());
        // 收入分类同名不受支出重名影响
        add_category_l1(&conn, "income", "🍽️ 餐饮", "").unwrap();
        delete_category_l1(&conn, "income", "🍽️ 餐饮").unwrap();

        // 新一级分类默认附带"其他"
        let groups = query_categories(&conn, "expense").unwrap();
        assert_eq!(
            groups
                .iter()
                .find(|g| g.l1 == "🐱 宠物")
                .unwrap()
                .l2
                .iter()
                .map(|x| x.name.as_str())
                .collect::<Vec<_>>(),
            vec!["其他"]
        );

        add_category_l2(&conn, "expense", "🐱 宠物", "猫粮", "").unwrap();
        rename_category_l2(&mut conn, "expense", "🐱 宠物", "猫粮", "猫砂").unwrap();
        let groups = query_categories(&conn, "expense").unwrap();
        assert!(groups
            .iter()
            .find(|g| g.l1 == "🐱 宠物")
            .unwrap()
            .l2
            .iter()
            .any(|x| x.name == "猫砂"));

        // 有账单的分类不能删除
        add(&conn, 50.0, "🐱 宠物", "猫砂", "2026-08-14", "");
        assert!(delete_category_l1(&conn, "expense", "🐱 宠物").is_err());
        assert!(delete_category_l2(&conn, "expense", "🐱 宠物", "猫砂").is_err());

        // 删除账单后可删分类
        let id = query_expenses(&conn, None).unwrap()[0].id;
        delete_expense(&conn, id).unwrap();
        delete_category_l1(&conn, "expense", "🐱 宠物").unwrap();
        let groups = query_categories(&conn, "expense").unwrap();
        assert!(!groups.iter().any(|g| g.l1 == "🐱 宠物"));
    }

    #[test]
    fn default_l2_protected() {
        let mut conn = test_conn();
        assert!(rename_category_l2(&mut conn, "expense", "🍽️ 餐饮", "午餐", "早午餐").is_err());
        assert!(delete_category_l2(&conn, "expense", "🍽️ 餐饮", "午餐").is_err());
        assert!(rename_category_l1(&mut conn, "expense", "🍽️ 餐饮", "美食").is_err());
        assert!(delete_category_l1(&conn, "expense", "🍽️ 餐饮").is_err());
        // 收入默认分类同样受保护
        assert!(rename_category_l1(&mut conn, "income", "💼 工资", "工资").is_err());
        assert!(delete_category_l2(&conn, "income", "💼 工资", "月薪").is_err());
        // 用户自建的分类不受影响
        add_category_l1(&conn, "expense", "🐱 宠物", "").unwrap();
        add_category_l2(&conn, "expense", "🐱 宠物", "猫粮", "").unwrap();
        rename_category_l2(&mut conn, "expense", "🐱 宠物", "猫粮", "猫砂").unwrap();
        delete_category_l2(&conn, "expense", "🐱 宠物", "猫砂").unwrap();
        delete_category_l1(&conn, "expense", "🐱 宠物").unwrap();
    }

    #[test]
    fn amount_cents_precision() {
        let conn = test_conn();
        add(&conn, 0.1, "🍽️ 餐饮", "零食", "2026-08-01", "");
        add(&conn, 0.2, "🍽️ 餐饮", "零食", "2026-08-02", "");
        let stats = calc_monthly_stats(&conn, "2026-08", None).unwrap();
        assert_eq!(stats.total, 0.3); // 按分存储,0.1+0.2 精确等于 0.3
        let list = query_expenses(&conn, None).unwrap();
        assert_eq!(list[0].amount, 0.2);
        assert_eq!(list[1].amount, 0.1);
    }

    #[test]
    fn rename_l1_updates_expenses() {
        let mut conn = test_conn();
        // 默认一级分类不可改名,改用自建分类验证"改名同步更新账单"
        add_category_l1(&conn, "expense", "🐱 宠物", "").unwrap();
        add_category_l2(&conn, "expense", "🐱 宠物", "猫粮", "").unwrap();
        add(&conn, 10.0, "🐱 宠物", "猫粮", "2026-08-14", "");
        rename_category_l1(&mut conn, "expense", "🐱 宠物", "🐶 狗狗").unwrap();
        let list = query_expenses(&conn, None).unwrap();
        assert_eq!(list[0].category_l1, "🐶 狗狗");
        assert_eq!(list[0].category_l2, "猫粮");
    }

    #[test]
    fn export_xlsx_smoke() {
        let conn = test_conn();
        add(&conn, 10.0, "🍽️ 餐饮", "午餐", "2026-08-14", "");
        let bytes = export_to_xlsx(&conn, None, None, None).unwrap();
        // xlsx 是 zip 格式，以 PK 开头
        assert!(bytes.starts_with(b"PK"));
    }

    #[test]
    fn export_csv_smoke() {
        let conn = test_conn();
        add(&conn, 10.0, "🍽️ 餐饮", "午餐", "2026-08-14", "");
        let csv = export_to_csv(&conn, None, None, None).unwrap();
        assert!(csv.contains("10,🍽️ 餐饮,午餐"));
    }
}
