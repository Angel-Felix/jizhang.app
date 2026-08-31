import { useState, useCallback, useEffect, lazy, Suspense, type CSSProperties, type ReactNode } from 'react';
import { invoke } from '@tauri-apps/api/core';
import AddExpense from './components/AddExpense';
import ExpenseList from './components/ExpenseList';
import BackupRestore from './components/BackupRestore';
import CategoryManager from './components/CategoryManager';
import DisplaySettings, { type DisplayPrefs } from './components/DisplaySettings';
import './App.css';

// 统计页懒加载:图表库(recharts)体积大,拆成独立分块,首屏更快
const Statistics = lazy(() => import('./components/Statistics'));

type View = 'add' | 'list' | 'stats' | 'backup' | 'categories' | 'display';

// 功能栏:主页置顶(独立项),其余按用途分组
const NAV_GROUPS: { title: string; items: { key: View; label: string }[] }[] = [
  {
    title: '常用',
    items: [
      { key: 'list', label: '账单' },
      { key: 'add', label: '记一笔' },
    ],
  },
  {
    title: '设置',
    items: [
      { key: 'categories', label: '分类管理' },
      { key: 'display', label: '显示设置' },
    ],
  },
  {
    title: '数据',
    items: [
      { key: 'backup', label: '备份与还原' },
    ],
  },
];

const DEFAULT_DISPLAY: DisplayPrefs = {
  layout: 'center',
  fontScale: 1,
  quickAddButton: true,
  theme: 'light',
  homeScope: 'year',
};

export default function App() {
  // 首页 = 统计(总览仪表盘)
  const [view, setView] = useState<View>('stats');
  // 数据刷新信号:记账/删除/还原/分类变动后 +1,各页面据此重新加载数据(不重建组件,页面状态保留)
  const [refreshTick, setRefreshTick] = useState(0);
  const [display, setDisplay] = useState<DisplayPrefs>(DEFAULT_DISPLAY);
  // 已保存的设置(与"即时预览"的 live 状态分开,未点「应用」的预览不会持久化)
  const [savedDisplay, setSavedDisplay] = useState<DisplayPrefs>(DEFAULT_DISPLAY);
  // 上次备份时间(epoch 毫秒,null 表示从未备份)
  const [lastBackupAt, setLastBackupAt] = useState<number | null>(null);
  const [systemDark, setSystemDark] = useState(false);

  // 跟随系统深色模式
  useEffect(() => {
    const mq = window.matchMedia('(prefers-color-scheme: dark)');
    const handler = (e: MediaQueryListEvent) => setSystemDark(e.matches);
    setSystemDark(mq.matches);
    mq.addEventListener('change', handler);
    return () => mq.removeEventListener('change', handler);
  }, []);

  // 启动时从配置文件加载设置(布局/字号/悬浮按钮)
  useEffect(() => {
    let cancelled = false;
    invoke<DisplayPrefs & { lastBackupAt?: number }>('get_app_settings')
      .then((s) => {
        if (cancelled) return;
        setLastBackupAt(typeof s.lastBackupAt === 'number' ? s.lastBackupAt : null);
        const loaded: DisplayPrefs = {
          layout: s.layout === 'left' || s.layout === 'right' ? s.layout : 'center',
          fontScale: typeof s.fontScale === 'number' ? s.fontScale : 1,
          quickAddButton: typeof s.quickAddButton === 'boolean' ? s.quickAddButton : true,
          theme:
            s.theme === 'dark' || s.theme === 'system' || s.theme === 'light'
              ? s.theme
              : 'light',
          homeScope:
            s.homeScope === 'day' || s.homeScope === 'month' || s.homeScope === 'year'
              ? s.homeScope
              : 'year',
        };
        setDisplay(loaded);
        setSavedDisplay(loaded);
      })
      .catch((err) => console.error('加载设置失败:', err));
    return () => {
      cancelled = true;
    };
  }, []);

  const handleChanged = useCallback(() => {
    setRefreshTick((t) => t + 1);
  }, []);

  // 即时预览:只改界面,不保存
  const handleDisplayPreview = useCallback((prefs: DisplayPrefs) => {
    setDisplay(prefs);
  }, []);

  // 应用:生效并保存
  const handleDisplayChange = useCallback((prefs: DisplayPrefs) => {
    setDisplay(prefs);
    setSavedDisplay(prefs);
    invoke('set_app_settings', {
      layout: prefs.layout,
      fontScale: prefs.fontScale,
      quickAddButton: prefs.quickAddButton,
      theme: prefs.theme,
      homeScope: prefs.homeScope,
    }).catch((err) => console.error('保存设置失败:', err));
  }, []);

  // 备份提醒:从未备份或超过 14 天未备份
  const backupStale =
    lastBackupAt === null || Date.now() - lastBackupAt > 14 * 24 * 3600 * 1000;

  // 所有页面常驻内存,切换只是显隐 → 页面状态(月份/筛选/草稿/滚动)切换后保留,重启才重置
  const theme = display.theme === 'system' ? (systemDark ? 'dark' : 'light') : display.theme;
  const panes: { key: View; node: ReactNode }[] = [
    { key: 'add', node: <AddExpense refreshTick={refreshTick} onAdded={handleChanged} /> },
    { key: 'list', node: <ExpenseList refreshTick={refreshTick} showQuickAdd={display.quickAddButton} /> },
    {
      key: 'stats',
      node: (
        <Suspense fallback={<p className="loading">加载中...</p>}>
          <Statistics
            refreshTick={refreshTick}
            theme={theme}
            initialScope={display.homeScope}
          />
        </Suspense>
      ),
    },
    {
      key: 'backup',
      node: (
        <BackupRestore
          lastBackupAt={lastBackupAt}
          onBackedUp={() => setLastBackupAt(Date.now())}
          onRestored={handleChanged}
        />
      ),
    },
    { key: 'categories', node: <CategoryManager refreshTick={refreshTick} onChanged={handleChanged} /> },
    {
      key: 'display',
      node: (
        <DisplaySettings
          prefs={savedDisplay}
          onPreview={handleDisplayPreview}
          onChange={handleDisplayChange}
        />
      ),
    },
  ];

  return (
    <div
      className="app"
      data-layout={display.layout}
      data-theme={theme}
      style={{ '--fs': display.fontScale } as CSSProperties}
    >
      <header className="app-header">
        <div className="header-left">
          <div className="logo-mark">¥</div>
          <h1 className="app-title">记账</h1>
          <span className="app-subtitle">每一笔，都算数</span>
        </div>
        <span className="app-version">v0.2.0</span>
      </header>

      <div className="app-body">
        <nav className="sidebar">
          <button
            className={`sidebar-item home-item ${view === 'stats' ? 'active' : ''}`}
            onClick={() => setView('stats')}
          >
            主页
          </button>
          {NAV_GROUPS.map((group) => (
            <div className="sidebar-group" key={group.title}>
              <div className="sidebar-group-title">{group.title}</div>
              {group.items.map((item) => (
                <button
                  key={item.key}
                  className={`sidebar-item ${view === item.key ? 'active' : ''}`}
                  onClick={() => setView(item.key)}
                >
                  {item.label}
                  {item.key === 'backup' && backupStale && <span className="nav-dot" />}
                </button>
              ))}
            </div>
          ))}
        </nav>

        <main className="app-main">
          {panes.map((p) => (
            <div className="view-pane" key={p.key} hidden={view !== p.key}>
              {p.node}
            </div>
          ))}
        </main>
      </div>
    </div>
  );
}
