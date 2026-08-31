import { useState, useEffect, useCallback, useRef } from 'react';
import { invoke } from '@tauri-apps/api/core';
import EditExpenseModal, { type Expense } from './EditExpenseModal';
import ConfirmDialog from './ConfirmDialog';
import QuickAddModal from './QuickAddModal';
import DatePicker from './DatePicker';
import { fetchCategories, type CategoryGroup } from '../data/categories';

interface MonthlyStats {
  total: number;
  income: number;
  balance: number;
  count: number;
  avg_daily: number;
  days_in_month: number;
}

interface ExpenseListProps {
  /** 数据刷新信号(记账/删除等变动后 +1) */
  refreshTick: number;
  /** 为 true 时显示右下角「记一笔」悬浮按钮(点击弹出快速记账小窗口) */
  showQuickAdd?: boolean;
}

export default function ExpenseList({ refreshTick, showQuickAdd }: ExpenseListProps) {
  const [expenses, setExpenses] = useState<Expense[]>([]);
  const [stats, setStats] = useState<MonthlyStats | null>(null);
  // 日期(年-月-日)+ 查看范围(整月/单日)
  const [date, setDate] = useState(() => new Date().toISOString().split('T')[0]);
  const [dayScope, setDayScope] = useState<'month' | 'day'>('month');
  const month = date.slice(0, 7);
  const [loading, setLoading] = useState(false);
  const [exporting, setExporting] = useState(false);
  const [exportingExcel, setExportingExcel] = useState(false);
  const [editing, setEditing] = useState<Expense | null>(null);
  const [deleting, setDeleting] = useState<Expense | null>(null);
  const [quickAdding, setQuickAdding] = useState(false);

  // 悬浮按钮拖拽(位置仅当次运行有效,重启回到默认右下角)
  const [fabPos, setFabPos] = useState<{ x: number; y: number } | null>(null);
  const fabDrag = useRef<{ startX: number; startY: number; baseX: number; baseY: number } | null>(null);
  const fabDragged = useRef(false);

  const onFabPointerDown = (e: React.PointerEvent<HTMLButtonElement>) => {
    const rect = e.currentTarget.getBoundingClientRect();
    fabDrag.current = { startX: e.clientX, startY: e.clientY, baseX: rect.left, baseY: rect.top };
    fabDragged.current = false;
    e.currentTarget.setPointerCapture(e.pointerId);
  };

  const onFabPointerMove = (e: React.PointerEvent<HTMLButtonElement>) => {
    const drag = fabDrag.current;
    if (!drag) return;
    const dx = e.clientX - drag.startX;
    const dy = e.clientY - drag.startY;
    if (Math.abs(dx) > 4 || Math.abs(dy) > 4) fabDragged.current = true;
    if (!fabDragged.current) return;
    const maxX = window.innerWidth - 150;
    const maxY = window.innerHeight - 60;
    setFabPos({
      x: Math.min(Math.max(0, drag.baseX + dx), maxX),
      y: Math.min(Math.max(0, drag.baseY + dy), maxY),
    });
  };

  const onFabPointerUp = () => {
    fabDrag.current = null;
  };
  const [filterL1, setFilterL1] = useState('');
  const [keyword, setKeyword] = useState('');
  const [groups, setGroups] = useState<CategoryGroup[]>([]);
  const [message, setMessage] = useState('');

  const loadData = useCallback(async () => {
    setLoading(true);
    try {
      const dayParam = dayScope === 'day' ? date : undefined;
      const [expData, statData] = await Promise.all([
        invoke<Expense[]>('get_expenses', { month, date: dayParam }),
        invoke<MonthlyStats>('get_monthly_stats', { month, date: dayParam }),
      ]);
      setExpenses(expData);
      setStats(statData);
    } catch (err) {
      console.error('加载数据失败:', err);
    } finally {
      setLoading(false);
    }
  }, [month, dayScope, date]);

  useEffect(() => {
    loadData();
  }, [loadData, refreshTick]);

  useEffect(() => {
    let cancelled = false;
    fetchCategories('expense')
      .then((g) => {
        if (cancelled) return;
        setGroups(g);
        setFilterL1((cur) => (g.some((x) => x.l1 === cur) ? cur : ''));
      })
      .catch((err) => console.error('加载分类失败:', err));
    return () => {
      cancelled = true;
    };
  }, [refreshTick]);

  const handleExport = async () => {
    setExporting(true);
    setMessage('');
    try {
      const result = await invoke<string>('export_csv_file', {
        month,
        categoryL1: filterL1 || undefined,
        keyword: keyword.trim() || undefined,
      });
      setMessage(result);
    } catch (err) {
      setMessage(`导出失败：${err}`);
    } finally {
      setExporting(false);
    }
  };

  const handleExportExcel = async () => {
    setExportingExcel(true);
    setMessage('');
    try {
      const result = await invoke<string>('export_xlsx_file', {
        month,
        categoryL1: filterL1 || undefined,
        keyword: keyword.trim() || undefined,
      });
      setMessage(result);
    } catch (err) {
      setMessage(`导出失败：${err}`);
    } finally {
      setExportingExcel(false);
    }
  };

  const confirmDelete = async () => {
    const target = deleting;
    if (!target) return;
    try {
      await invoke('delete_expense', { id: target.id });
      setMessage('');
      loadData();
    } catch (err) {
      setMessage(`删除失败：${err}`);
    } finally {
      setDeleting(null);
    }
  };

  const filteredExpenses = expenses.filter((e) => {
    if (filterL1 && e.category_l1 !== filterL1) return false;
    const kw = keyword.trim().toLowerCase();
    if (kw) {
      const hay = `${e.amount} ${e.category_l1} ${e.category_l2} ${e.date} ${e.note}`.toLowerCase();
      if (!hay.includes(kw)) return false;
    }
    return true;
  });

  return (
    <div className="expense-list">
      <div className="section-header">
        <h2>账单</h2>
        <div className="header-controls">
          <input
            type="text"
            className="search-input"
            placeholder="搜索金额/分类/备注"
            value={keyword}
            onChange={(e) => setKeyword(e.target.value)}
          />
          <select
            value={filterL1}
            onChange={(e) => setFilterL1(e.target.value)}
          >
            <option value="">全部分类</option>
            {groups.map((g) => (
              <option key={g.l1} value={g.l1}>
                {g.l2[0]?.icon ? `${g.l2[0].icon} ${g.l1}` : g.l1}
              </option>
            ))}
          </select>
          <div className="seg-group scope-seg">
            <button
              className={`seg-btn ${dayScope === 'month' ? 'active' : ''}`}
              onClick={() => setDayScope('month')}
            >
              月
            </button>
            <button
              className={`seg-btn ${dayScope === 'day' ? 'active' : ''}`}
              onClick={() => setDayScope('day')}
            >
              日
            </button>
          </div>
          <DatePicker value={date} onChange={setDate} />
          <button className="btn-secondary" onClick={handleExport} disabled={exporting}>
            {exporting ? '导出中...' : '导出 CSV'}
          </button>
          <button className="btn-secondary" onClick={handleExportExcel} disabled={exportingExcel}>
            {exportingExcel ? '导出中...' : '导出 Excel'}
          </button>
        </div>
      </div>

      {message && <p className={`message ${message.includes('成功') || message.startsWith('已') ? 'success' : 'error'}`}>{message}</p>}

      {stats && (
        <div className="stats-cards">
          <div className="stat-card">
            <div className="stat-value">¥{stats.total.toLocaleString()}</div>
            <div className="stat-label">{dayScope === 'day' ? '当日支出' : '本月支出'}</div>
          </div>
          <div className="stat-card">
            <div className="stat-value income">¥{stats.income.toLocaleString()}</div>
            <div className="stat-label">{dayScope === 'day' ? '当日收入' : '本月收入'}</div>
          </div>
          <div className="stat-card">
            <div className={`stat-value ${stats.balance >= 0 ? 'income' : 'negative'}`}>
              {stats.balance < 0 ? '-' : ''}¥{Math.abs(stats.balance).toLocaleString()}
            </div>
            <div className="stat-label">结余</div>
          </div>
          <div className="stat-card">
            <div className="stat-value">{stats.count} 笔</div>
            <div className="stat-label">记录笔数</div>
          </div>
        </div>
      )}

      {loading ? (
        <p className="loading">加载中...</p>
      ) : expenses.length === 0 ? (
        <div className="empty-state">
          <p>{dayScope === 'day' ? '当日暂无记录' : '本月暂无支出记录'}</p>
          <p className="hint">去「记一笔」添加你的第一笔账单吧</p>
        </div>
      ) : filteredExpenses.length === 0 ? (
        <div className="empty-state">
          <p>{keyword.trim() ? '没有找到匹配的记录' : '该分类暂无记录'}</p>
          <p className="hint">换个关键词、分类或日期看看吧</p>
        </div>
      ) : (
        <div className="expense-table-wrap">
          <table className="expense-table">
            <thead>
              <tr>
                <th>日期</th>
                <th>分类</th>
                <th>金额</th>
                <th>备注</th>
                <th>操作</th>
              </tr>
            </thead>
            <tbody>
              {filteredExpenses.map((e) => (
                <tr key={e.id}>
                  <td>{e.date}</td>
                  <td>
                    <span className={`kind-badge ${e.kind === 'income' ? '' : 'empty'}`}>收</span>
                    {e.category_l1} / {e.category_l2}
                  </td>
                  <td className={`amount ${e.kind === 'income' ? 'income' : ''}`}>
                    ¥{e.amount.toFixed(2)}
                  </td>
                  <td className="note">{e.note || '-'}</td>
                  <td className="actions">
                    <button className="btn-small" onClick={() => setEditing(e)}>编辑</button>
                    <button className="btn-small btn-danger" onClick={() => setDeleting(e)}>删除</button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      {editing && (
        <EditExpenseModal
          expense={editing}
          onClose={() => setEditing(null)}
          onSaved={() => {
            setEditing(null);
            loadData();
          }}
        />
      )}

      {deleting && (
        <ConfirmDialog
          title="是否删除这笔记录？"
          message={`¥${deleting.amount.toFixed(2)} · ${deleting.category_l1} / ${deleting.category_l2} · ${deleting.date}\n删除后无法恢复。`}
          confirmText="删除"
          cancelText="取消"
          danger
          onConfirm={confirmDelete}
          onCancel={() => setDeleting(null)}
        />
      )}

      {showQuickAdd && (
        <button
          className="fab"
          style={
            fabPos
              ? { left: fabPos.x, top: fabPos.y, right: 'auto', bottom: 'auto' }
              : undefined
          }
          onPointerDown={onFabPointerDown}
          onPointerMove={onFabPointerMove}
          onPointerUp={onFabPointerUp}
          onClick={() => {
            if (!fabDragged.current) setQuickAdding(true);
          }}
          title="记一笔(按住可拖动)"
        >
          ＋ 记一笔
        </button>
      )}

      {quickAdding && (
        <QuickAddModal
          onClose={() => setQuickAdding(false)}
          onSaved={() => {
            setQuickAdding(false);
            loadData();
          }}
        />
      )}
    </div>
  );
}
