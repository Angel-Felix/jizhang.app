import { useState, useEffect, useCallback } from 'react';
import { invoke } from '@tauri-apps/api/core';
import ConfirmDialog from './ConfirmDialog';
import IconPicker from './IconPicker';
import { fetchCategories, type CategoryGroup } from '../data/categories';

interface CategoryManagerProps {
  /** 数据刷新信号(记账/删除等变动后 +1) */
  refreshTick: number;
  onChanged: () => void;
}

interface PendingDelete {
  l1: string;
  l2: string;
}

export default function CategoryManager({ refreshTick, onChanged }: CategoryManagerProps) {
  const [kind, setKind] = useState<'expense' | 'income'>('expense');
  const [groups, setGroups] = useState<CategoryGroup[]>([]);
  const [newL1, setNewL1] = useState('');
  const [newL1Icon, setNewL1Icon] = useState('');
  const [newL2s, setNewL2s] = useState<Record<string, string>>({});
  const [newL2Icons, setNewL2Icons] = useState<Record<string, string>>({});
  const [message, setMessage] = useState('');
  const [pendingDelete, setPendingDelete] = useState<PendingDelete | null>(null);
  // 排序模式:开启后出现 ↑↓ 按钮调整顺序
  const [editMode, setEditMode] = useState(false);

  const reload = useCallback(async () => {
    try {
      setGroups(await fetchCategories(kind));
    } catch (err) {
      setMessage(`加载分类失败：${String(err)}`);
    }
  }, [kind]);

  useEffect(() => {
    reload();
  }, [reload, refreshTick]);

  const run = async (fn: () => Promise<void>) => {
    setMessage('');
    try {
      await fn();
    } catch (err) {
      setMessage(String(err));
    }
  };

  // 把当前顺序保存到数据库
  const persistOrder = (orderedGroups: CategoryGroup[]) => {
    invoke('reorder_categories', {
      kind,
      ordered: orderedGroups.map((g) => ({ l1: g.l1, l2: g.l2.map((i) => i.name) })),
    }).catch((err) => setMessage(String(err)));
  };

  const moveL1 = (index: number, delta: number) => {
    const to = index + delta;
    if (to < 0 || to >= groups.length) return;
    const next = [...groups];
    const [item] = next.splice(index, 1);
    next.splice(to, 0, item);
    setGroups(next);
    persistOrder(next);
  };

  const moveL2 = (l1: string, index: number, delta: number) => {
    const group = groups.find((g) => g.l1 === l1);
    if (!group) return;
    const to = index + delta;
    if (to < 0 || to >= group.l2.length) return;
    const nextL2 = [...group.l2];
    const [item] = nextL2.splice(index, 1);
    nextL2.splice(to, 0, item);
    const next = groups.map((g) => (g.l1 === l1 ? { ...g, l2: nextL2 } : g));
    setGroups(next);
    persistOrder(next);
  };

  const handleAddL1 = () =>
    run(async () => {
      const name = newL1.trim();
      if (!name) {
        setMessage('请输入分类名称');
        return;
      }
      const result = await invoke<string>('add_category_l1', { kind, l1: name, icon: newL1Icon });
      setMessage(result);
      setNewL1('');
      setNewL1Icon('');
      await reload();
      onChanged();
    });

  const handleAddL2 = (l1: string) =>
    run(async () => {
      const name = (newL2s[l1] || '').trim();
      if (!name) {
        setMessage('请输入分类名称');
        return;
      }
      const result = await invoke<string>('add_category_l2', {
        kind,
        l1,
        l2: name,
        icon: newL2Icons[l1] || '',
      });
      setMessage(result);
      setNewL2s((m) => ({ ...m, [l1]: '' }));
      setNewL2Icons((m) => ({ ...m, [l1]: '' }));
      await reload();
      onChanged();
    });

  const handleRenameL1 = (oldL1: string) => {
    const name = prompt(`重命名「${oldL1}」，请输入新名称：`, oldL1);
    if (name === null || name.trim() === '' || name.trim() === oldL1) return;
    run(async () => {
      const result = await invoke<string>('rename_category_l1', { kind, oldL1, newL1: name.trim() });
      setMessage(result);
      await reload();
      onChanged();
    });
  };

  const handleRenameL2 = (l1: string, oldL2: string) => {
    const name = prompt(`重命名「${l1} / ${oldL2}」，请输入新名称：`, oldL2);
    if (name === null || name.trim() === '' || name.trim() === oldL2) return;
    run(async () => {
      const result = await invoke<string>('rename_category_l2', { kind, l1, oldL2, newL2: name.trim() });
      setMessage(result);
      await reload();
      onChanged();
    });
  };

  const handleDeleteL1 = (l1: string) => {
    setPendingDelete({ l1, l2: '' });
  };

  const handleDeleteL2 = (l1: string, l2: string) => {
    setPendingDelete({ l1, l2 });
  };

  const confirmDelete = () =>
    run(async () => {
      const target = pendingDelete;
      if (!target) return;
      const result =
        target.l2 === ''
          ? await invoke<string>('delete_category_l1', { kind, l1: target.l1 })
          : await invoke<string>('delete_category_l2', { kind, l1: target.l1, l2: target.l2 });
      setMessage(result);
      setPendingDelete(null);
      await reload();
      onChanged();
    });

  return (
    <div className="category-manager">
      <h2>分类管理</h2>
      <p className="settings-desc">
        支出和收入各自独立一套分类。提示：自带的默认分类不可修改、不可删除；已记过账的分类也不能删除，需要先把相关账单改到其他分类。
      </p>

      <div className="kind-toolbar">
        <div className="seg-group kind-seg">
          <button
            className={`seg-btn ${kind === 'expense' ? 'active' : ''}`}
            onClick={() => {
              setKind('expense');
              setMessage('');
            }}
          >
            支出分类
          </button>
          <button
            className={`seg-btn ${kind === 'income' ? 'active' : ''}`}
            onClick={() => {
              setKind('income');
              setMessage('');
            }}
          >
            收入分类
          </button>
        </div>
        <button
          className={`btn-secondary sort-toggle ${editMode ? 'active' : ''}`}
          onClick={() => setEditMode((v) => !v)}
        >
          {editMode ? '完成排序' : '调整顺序'}
        </button>
      </div>

      {editMode && (
        <p className="settings-desc sort-hint">
          排序模式中：用 ↑↓ 调整分类顺序，调整自动保存。点「完成排序」退出。
        </p>
      )}

      <div className="settings-card">
        <h3>添加一级分类</h3>
        <div className="add-row">
          <IconPicker value={newL1Icon} onChange={setNewL1Icon} />
          <input
            type="text"
            placeholder={kind === 'expense' ? '例如：宠物' : '例如：房租收入'}
            value={newL1}
            onChange={(e) => setNewL1(e.target.value)}
            onKeyDown={(e) => e.key === 'Enter' && handleAddL1()}
          />
          <button className="btn-primary" onClick={handleAddL1}>添加</button>
        </div>
      </div>

      {groups.map((g, gi) => {
        const isDefaultL1 = g.l2.some((item) => item.isDefault);
        return (
          <div className="settings-card category-card" key={g.l1}>
            <div className="category-l1-header">
              <span
                className="category-l1-name"
                title={isDefaultL1 ? '默认分类，不可修改' : undefined}
              >
                {g.l2[0]?.icon && <span className="cat-icon">{g.l2[0].icon}</span>}
                {g.l1}
              </span>
              <div>
                {editMode && (
                  <>
                    <button className="btn-small" disabled={gi === 0} onClick={() => moveL1(gi, -1)}>↑</button>
                    <button className="btn-small" disabled={gi === groups.length - 1} onClick={() => moveL1(gi, 1)}>↓</button>
                  </>
                )}
                {!isDefaultL1 && (
                  <>
                    <button className="btn-small" onClick={() => handleRenameL1(g.l1)}>重命名</button>
                    <button className="btn-small btn-danger" onClick={() => handleDeleteL1(g.l1)}>删除</button>
                  </>
                )}
              </div>
            </div>

            <div className="category-l2-chips">
              {g.l2.map((item, ii) => (
                <span
                  className="category-chip"
                  key={item.name}
                  title={item.isDefault ? '默认分类，不可修改' : undefined}
                >
                  {editMode && (
                    <button className="chip-btn" disabled={ii === 0} onClick={() => moveL2(g.l1, ii, -1)} title="左移">←</button>
                  )}
                  {item.icon && <span className="cat-icon">{item.icon}</span>}
                  {item.name}
                  {editMode && (
                    <button className="chip-btn" disabled={ii === g.l2.length - 1} onClick={() => moveL2(g.l1, ii, 1)} title="右移">→</button>
                  )}
                  {!item.isDefault && !editMode && (
                    <>
                      <button className="chip-btn" title="重命名" onClick={() => handleRenameL2(g.l1, item.name)}>改</button>
                      <button className="chip-btn chip-btn-danger" title="删除" onClick={() => handleDeleteL2(g.l1, item.name)}>✕</button>
                    </>
                  )}
                </span>
              ))}
            </div>

            <div className="add-row">
              <IconPicker
                value={newL2Icons[g.l1] || ''}
                onChange={(ic) => setNewL2Icons((m) => ({ ...m, [g.l1]: ic }))}
              />
              <input
                type="text"
                placeholder={`给「${g.l1}」添加二级分类`}
                value={newL2s[g.l1] || ''}
                onChange={(e) => setNewL2s((m) => ({ ...m, [g.l1]: e.target.value }))}
                onKeyDown={(e) => e.key === 'Enter' && handleAddL2(g.l1)}
              />
              <button className="btn-secondary" onClick={() => handleAddL2(g.l1)}>添加</button>
            </div>
          </div>
        );
      })}

      {message && <p className={`message ${message.includes('成功') || message.startsWith('已') ? 'success' : 'error'}`}>{message}</p>}

      {pendingDelete && (
        <ConfirmDialog
          title={
            pendingDelete.l2 === ''
              ? '是否删除这个一级分类？'
              : '是否删除这个二级分类？'
          }
          message={
            pendingDelete.l2 === ''
              ? `「${pendingDelete.l1}」下的所有二级分类会一并删除，且删除后无法恢复。`
              : `「${pendingDelete.l1} / ${pendingDelete.l2}」删除后无法恢复。`
          }
          confirmText="删除"
          cancelText="取消"
          danger
          onConfirm={confirmDelete}
          onCancel={() => setPendingDelete(null)}
        />
      )}
    </div>
  );
}
