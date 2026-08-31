# 💰 记账

简单好用的个人记账桌面应用（Windows / Mac），**纯本地存储，数据不上传任何服务器**。

## 功能

- 🏠 **主页（统计仪表盘）**：日 / 月 / 年三档总览，收入·支出·结余·储蓄率·净资产五指标，收支对比柱状图、净资产走势曲线、每日支出图、分类构成环形图
- 📝 **记一笔**：支出/收入切换、金额、两级分类（可选图标）、日期（年-月-日三框 + 上一天/下一天）、备注，回车即可提交
- 📋 **账单**：按月/按日查看、关键词搜索、按分类筛选、编辑/删除单笔记录（静音确认框，Enter 确认 / Esc 取消）、导出 CSV / Excel（跟随当前筛选）
- 🏷️ **分类管理**：支出/收入两套独立分类体系，自定义添加（含图标选择）/重命名/删除，排序模式调整顺序；默认分类受保护
- 📦 **备份与还原**：一键备份账本文件；还原前自动备份当前数据；CSV 导入（重复自动跳过）；超过 14 天未备份有提醒
- 🎨 **显示设置**：深色模式（明/暗/跟随系统）、内容布局、字号档位、主页默认视图、账单页悬浮「记一笔」按钮（可拖动）
- 🔢 **金额精度**：数据库按"分"存整数，0.1 + 0.2 永远精确等于 0.3

## 技术栈

Tauri 2 · React 19 · TypeScript · Vite · Rust · SQLite（rusqlite，bundled）· Recharts · rust_xlsxwriter · csv

## 数据存储

- Windows：`D:\JizhangData\jizhang.db`（D 盘不存在时自动退回 `%APPDATA%\记账`；可用环境变量 `JIZHANG_DATA_DIR` 覆盖）
- Mac：`~/Library/Application Support/记账/jizhang.db`

备份这一个文件即可备份全部账本（应用内「备份与还原」页可一键完成）。配置文件 `settings.json` 同目录。

## 开发

环境要求：Node.js、Rust（GNU 工具链）、Git Bash（Windows）。

> ⚠️ 本机因系统用户名含中文，Rust 工具链安装在自定义路径（`D:\rust-home` 等，为节省 C 盘空间），必须用项目脚本启动，详见 [CLAUDE.md](CLAUDE.md)。

```bash
bash dev.sh     # 开发模式运行
bash build.sh   # 生产打包（产物：src-tauri/target/release/jizhang.exe）
npm run lint    # 代码检查
cargo test --release  # 后端单元测试（在 src-tauri/ 目录下；本机需用 --release，debug 版有 DLL 加载问题）
```

## 分发

把 `src-tauri/target/release/jizhang.exe` 与同目录的 `WebView2Loader.dll` 一起打包发给别人即可（绿色版，免安装；Windows 10/11 自带所需运行环境）。

## 项目文档

完整产品文档、架构说明与全部决策记录见 [CLAUDE.md](CLAUDE.md)。
