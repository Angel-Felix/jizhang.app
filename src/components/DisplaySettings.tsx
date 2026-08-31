import { useState, useEffect } from 'react';

export interface DisplayPrefs {
  layout: 'center' | 'left' | 'right';
  fontScale: number;
  /** 账单页右下角「记一笔」悬浮按钮 */
  quickAddButton: boolean;
  /** 主题 */
  theme: 'light' | 'dark' | 'system';
  /** 主页(统计页)默认视图 */
  homeScope: 'day' | 'month' | 'year';
}

interface DisplaySettingsProps {
  /** 已保存的设置(用于判断是否有未应用的修改) */
  prefs: DisplayPrefs;
  /** 即时预览(不保存) */
  onPreview: (prefs: DisplayPrefs) => void;
  /** 应用并保存 */
  onChange: (prefs: DisplayPrefs) => void;
}

const FONT_SCALE_OPTIONS = [
  { value: 0.9, label: '小' },
  { value: 1, label: '标准' },
  { value: 1.1, label: '大' },
];

const LAYOUT_OPTIONS: { value: DisplayPrefs['layout']; label: string }[] = [
  { value: 'left', label: '靠左' },
  { value: 'center', label: '居中' },
  { value: 'right', label: '靠右' },
];

const THEME_OPTIONS: { value: DisplayPrefs['theme']; label: string }[] = [
  { value: 'light', label: '浅色' },
  { value: 'dark', label: '深色' },
  { value: 'system', label: '跟随系统' },
];

export default function DisplaySettings({ prefs, onPreview, onChange }: DisplaySettingsProps) {
  // 草稿模式:点击立即预览(不保存),点「应用」才保存
  const [draft, setDraft] = useState<DisplayPrefs>(prefs);
  const dirty = JSON.stringify(draft) !== JSON.stringify(prefs);

  // 外部设置变化(启动加载/应用后)同步到草稿
  useEffect(() => {
    setDraft(prefs);
  }, [prefs]);

  // 更新草稿并即时预览
  const update = (p: DisplayPrefs) => {
    setDraft(p);
    onPreview(p);
  };

  return (
    <div className="display-settings">
      <h2>显示设置</h2>
      <p className="settings-desc">点击选项立即预览效果;点「应用」保存,重启软件后依然有效。</p>

      <div className="settings-card">
        <h3>内容布局</h3>
        <p className="settings-desc">全屏时,表单类页面(记一笔、备份、分类管理)的摆放方式。</p>
        <div className="seg-group">
          {LAYOUT_OPTIONS.map((opt) => (
            <button
              key={opt.value}
              className={`seg-btn ${draft.layout === opt.value ? 'active' : ''}`}
              onClick={() => update({ ...draft, layout: opt.value })}
            >
              {opt.label}
            </button>
          ))}
        </div>
      </div>

      <div className="settings-card">
        <h3>主页默认视图</h3>
        <p className="settings-desc">打开软件时,主页默认显示哪一档(日 / 月 / 年)。</p>
        <div className="seg-group">
          <button
            className={`seg-btn ${draft.homeScope === 'day' ? 'active' : ''}`}
            onClick={() => update({ ...draft, homeScope: 'day' })}
          >
            日
          </button>
          <button
            className={`seg-btn ${draft.homeScope === 'month' ? 'active' : ''}`}
            onClick={() => update({ ...draft, homeScope: 'month' })}
          >
            月
          </button>
          <button
            className={`seg-btn ${draft.homeScope === 'year' ? 'active' : ''}`}
            onClick={() => update({ ...draft, homeScope: 'year' })}
          >
            年
          </button>
        </div>
      </div>

      <div className="settings-card">
        <h3>主题</h3>
        <p className="settings-desc">深色模式晚上记账不刺眼;「跟随系统」会随 Windows 的深浅色设置自动切换。</p>
        <div className="seg-group">
          {THEME_OPTIONS.map((opt) => (
            <button
              key={opt.value}
              className={`seg-btn ${draft.theme === opt.value ? 'active' : ''}`}
              onClick={() => update({ ...draft, theme: opt.value })}
            >
              {opt.label}
            </button>
          ))}
        </div>
      </div>

      <div className="settings-card">
        <h3>界面字号</h3>
        <p className="settings-desc">整体文字的大小档位。</p>
        <div className="seg-group">
          {FONT_SCALE_OPTIONS.map((opt) => (
            <button
              key={opt.value}
              className={`seg-btn ${draft.fontScale === opt.value ? 'active' : ''}`}
              onClick={() => update({ ...draft, fontScale: opt.value })}
            >
              {opt.label}
            </button>
          ))}
        </div>
      </div>

      <div className="settings-card">
        <h3>账单页快捷按钮</h3>
        <p className="settings-desc">在账单页右下角显示一个「记一笔」悬浮按钮,点击直接弹出记账小窗口。</p>
        <div className="seg-group">
          <button
            className={`seg-btn ${draft.quickAddButton ? 'active' : ''}`}
            onClick={() => update({ ...draft, quickAddButton: true })}
          >
            开启
          </button>
          <button
            className={`seg-btn ${!draft.quickAddButton ? 'active' : ''}`}
            onClick={() => update({ ...draft, quickAddButton: false })}
          >
            关闭
          </button>
        </div>
      </div>

      <button className="btn-primary" disabled={!dirty} onClick={() => onChange(draft)}>
        {dirty ? '应用' : '已应用'}
      </button>
      {dirty && (
        <p className="settings-desc apply-hint">有未应用的修改,点击「应用」保存。</p>
      )}
    </div>
  );
}
