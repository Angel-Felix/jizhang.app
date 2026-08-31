import { useState, useEffect, useRef, useCallback } from 'react';
import { invoke } from '@tauri-apps/api/core';
import {
  fetchCategories,
  getLevel2Categories,
  getLevel2Items,
  type CategoryGroup,
} from '../data/categories';
import DatePicker from './DatePicker';

interface QuickAddModalProps {
  onClose: () => void;
  onSaved: () => void;
}

export default function QuickAddModal({ onClose, onSaved }: QuickAddModalProps) {
  const [groups, setGroups] = useState<CategoryGroup[]>([]);
  const [kind, setKind] = useState<'expense' | 'income'>('expense');
  const [amount, setAmount] = useState('');
  const [categoryL1, setCategoryL1] = useState('');
  const [categoryL2, setCategoryL2] = useState('');
  const [date, setDate] = useState(new Date().toISOString().split('T')[0]);
  const [note, setNote] = useState('');
  const [submitting, setSubmitting] = useState(false);
  const [message, setMessage] = useState('');

  const categoryL1Ref = useRef('');
  useEffect(() => {
    categoryL1Ref.current = categoryL1;
  }, [categoryL1]);

  const refreshCategories = useCallback(async () => {
    try {
      const g = await fetchCategories(kind);
      if (g.length === 0) return;
      setGroups(g);
      const l1 = g.some((x) => x.l1 === categoryL1Ref.current)
        ? categoryL1Ref.current
        : g[0].l1;
      const subs = getLevel2Categories(g, l1);
      setCategoryL1(l1);
      setCategoryL2((cur) => (subs.includes(cur) ? cur : subs[0] || ''));
    } catch (err) {
      setMessage(`加载分类失败：${err}`);
    }
  }, [kind]);

  useEffect(() => {
    refreshCategories();
  }, [refreshCategories]);

  const handleL1Change = (l1: string) => {
    setCategoryL1(l1);
    const subCategories = getLevel2Categories(groups, l1);
    setCategoryL2(subCategories[0] || '');
  };

  const handleSubmit = async () => {
    const numAmount = parseFloat(amount);
    if (isNaN(numAmount) || numAmount <= 0) {
      setMessage('请输入有效的金额');
      return;
    }
    if (numAmount > 99999999) {
      setMessage('金额不能超过 99,999,999 元');
      return;
    }

    setSubmitting(true);
    setMessage('');
    try {
      await invoke('add_expense', {
        amount: Math.round(numAmount * 100) / 100,
        kind,
        categoryL1,
        categoryL2,
        date,
        note: note.trim(),
      });
      onSaved();
    } catch (err) {
      setMessage(`记录失败：${err}`);
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal quick-add-modal" onClick={(e) => e.stopPropagation()}>
        <h3>记一笔</h3>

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
            onKeyDown={(e) => e.key === 'Enter' && handleSubmit()}
            autoFocus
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
            onKeyDown={(e) => e.key === 'Enter' && handleSubmit()}
          />
        </div>

        <div className="modal-actions">
          <button className="btn-secondary" onClick={onClose} disabled={submitting}>
            取消
          </button>
          <button className="btn-primary" onClick={handleSubmit} disabled={submitting}>
            {submitting ? '记录中...' : '记录'}
          </button>
        </div>

        {message && <p className={`message ${message.includes('成功') || message.startsWith('已') ? 'success' : 'error'}`}>{message}</p>}
      </div>
    </div>
  );
}
