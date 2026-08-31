import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import {
  fetchCategories,
  getLevel2Categories,
  getLevel2Items,
  type CategoryGroup,
} from '../data/categories';
import DatePicker from './DatePicker';

export interface Expense {
  id: number;
  amount: number;
  category_l1: string;
  category_l2: string;
  date: string;
  note: string;
  created_at: string;
  /** expense 支出 / income 收入 */
  kind: string;
}

interface EditExpenseModalProps {
  expense: Expense;
  onClose: () => void;
  onSaved: () => void;
}

export default function EditExpenseModal({ expense, onClose, onSaved }: EditExpenseModalProps) {
  const [groups, setGroups] = useState<CategoryGroup[]>([]);
  const [kind, setKind] = useState<'expense' | 'income'>(
    expense.kind === 'income' ? 'income' : 'expense'
  );
  const [amount, setAmount] = useState(expense.amount.toFixed(2));
  const [categoryL1, setCategoryL1] = useState(expense.category_l1);
  const [categoryL2, setCategoryL2] = useState(expense.category_l2);
  const [date, setDate] = useState(expense.date);
  const [note, setNote] = useState(expense.note);
  const [saving, setSaving] = useState(false);
  const [message, setMessage] = useState('');

  useEffect(() => {
    let cancelled = false;
    fetchCategories(kind)
      .then((g) => {
        if (cancelled) return;
        setGroups(g);
        // 切换类型后当前分类可能不存在,回退到第一个
        setCategoryL1((cur) => (g.some((x) => x.l1 === cur) ? cur : g[0]?.l1 ?? ''));
        setCategoryL2((cur) => {
          const l1 = g.some((x) => x.l1 === categoryL1) ? categoryL1 : g[0]?.l1 ?? '';
          const subs = g.find((x) => x.l1 === l1)?.l2.map((i) => i.name) ?? [];
          return subs.includes(cur) ? cur : subs[0] ?? '';
        });
      })
      .catch((err) => setMessage(`加载分类失败：${err}`));
    return () => {
      cancelled = true;
    };
  }, [kind]);

  const handleL1Change = (l1: string) => {
    setCategoryL1(l1);
    const subCategories = getLevel2Categories(groups, l1);
    setCategoryL2(subCategories[0] || '');
  };

  const handleSave = async () => {
    const numAmount = parseFloat(amount);
    if (isNaN(numAmount) || numAmount <= 0) {
      setMessage('请输入有效的金额');
      return;
    }
    if (numAmount > 99999999) {
      setMessage('金额不能超过 99,999,999 元');
      return;
    }

    setSaving(true);
    setMessage('');
    try {
      await invoke('update_expense', {
        id: expense.id,
        amount: Math.round(numAmount * 100) / 100,
        kind,
        categoryL1,
        categoryL2,
        date,
        note: note.trim(),
      });
      onSaved();
    } catch (err) {
      setMessage(`保存失败：${err}`);
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal" onClick={(e) => e.stopPropagation()}>
        <h3>编辑账单</h3>

        <div className="seg-group kind-seg">
          <button
            className={`seg-btn ${kind === 'expense' ? 'active' : ''}`}
            onClick={() => setKind('expense')}
          >
            支出
          </button>
          <button
            className={`seg-btn ${kind === 'income' ? 'active' : ''}`}
            onClick={() => setKind('income')}
          >
            收入
          </button>
        </div>

        <div className="form-group">
          <label>金额（元）</label>
          <input
            type="number"
            step="0.01"
            min="0.01"
            max="99999999"
            placeholder="例如：12.50"
            value={amount}
            onChange={(e) => setAmount(e.target.value)}
            onKeyDown={(e) => e.key === 'Enter' && handleSave()}
          />
        </div>

        <div className="form-row">
          <div className="form-group">
            <label>一级分类</label>
            <select value={categoryL1} onChange={(e) => handleL1Change(e.target.value)}>
              {groups.map((g) => (
                <option key={g.l1} value={g.l1}>
                  {g.l2[0]?.icon ? `${g.l2[0].icon} ${g.l1}` : g.l1}
                </option>
              ))}
            </select>
          </div>

          <div className="form-group">
            <label>二级分类</label>
            <select value={categoryL2} onChange={(e) => setCategoryL2(e.target.value)}>
              {getLevel2Items(groups, categoryL1).map((item) => (
                <option key={item.name} value={item.name}>
                  {item.icon ? `${item.icon} ${item.name}` : item.name}
                </option>
              ))}
            </select>
          </div>
        </div>

        <div className="form-group">
          <label>日期</label>
          <div className="date-row">
            <DatePicker value={date} onChange={setDate} />
            <button className="btn-secondary" onClick={() => setDate(new Date().toISOString().split('T')[0])}>
              今天
            </button>
            <button
              className="btn-secondary"
              onClick={() => {
                const d = new Date();
                d.setDate(d.getDate() - 1);
                setDate(d.toISOString().split('T')[0]);
              }}
            >
              昨天
            </button>
          </div>
        </div>

        <div className="form-group">
          <label>备注（选填）</label>
          <input
            type="text"
            placeholder="例如：午餐外卖"
            value={note}
            onChange={(e) => setNote(e.target.value)}
            onKeyDown={(e) => e.key === 'Enter' && handleSave()}
          />
        </div>

        <div className="modal-actions">
          <button
            className="btn-primary"
            onClick={handleSave}
            disabled={saving}
          >
            {saving ? '保存中...' : '保存'}
          </button>
          <button className="btn-secondary" onClick={onClose} disabled={saving}>
            取消
          </button>
        </div>

        {message && <p className={`message ${message.includes('成功') || message.startsWith('已') ? 'success' : 'error'}`}>{message}</p>}
      </div>
    </div>
  );
}
