import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import ConfirmDialog from './ConfirmDialog';

interface BackupRestoreProps {
  /** 上次备份时间(epoch 毫秒,null 表示从未备份) */
  lastBackupAt: number | null;
  /** 备份成功后回调 */
  onBackedUp: () => void;
  onRestored: () => void;
}

export default function BackupRestore({ lastBackupAt, onBackedUp, onRestored }: BackupRestoreProps) {
  const [backingUp, setBackingUp] = useState(false);
  const [restoring, setRestoring] = useState(false);
  const [importing, setImporting] = useState(false);
  const [confirmOpen, setConfirmOpen] = useState(false);
  const [message, setMessage] = useState('');

  const handleBackup = async () => {
    setBackingUp(true);
    setMessage('');
    try {
      const result: string = await invoke('backup_db');
      setMessage(result);
      onBackedUp();
    } catch (err) {
      setMessage(String(err));
    } finally {
      setBackingUp(false);
    }
  };

  const handleImport = async () => {
    setImporting(true);
    setMessage('');
    try {
      const result = await invoke<string>('import_csv_file');
      setMessage(result);
      onRestored();
    } catch (err) {
      setMessage(String(err));
    } finally {
      setImporting(false);
    }
  };

  const confirmRestore = async () => {
    setRestoring(true);
    setMessage('');
    try {
      const result: string = await invoke('restore_db');
      setMessage(result);
      onRestored();
    } catch (err) {
      setMessage(String(err));
    } finally {
      setRestoring(false);
      setConfirmOpen(false);
    }
  };

  return (
    <div className="backup-restore">
      <h2>备份与还原</h2>

      <div className="settings-card">
        <h3>数据备份</h3>
        <p className="settings-desc">
          把全部账本数据保存成一个备份文件。建议定期备份，并存到安全的地方（如 U 盘、网盘）。
        </p>
        <button className="btn-primary" onClick={handleBackup} disabled={backingUp}>
          {backingUp ? '备份中...' : '立即备份'}
        </button>
        <p className="backup-info">
          {lastBackupAt === null
            ? '还没有备份过，建议尽快备份一次。'
            : `上次备份：${Math.max(0, Math.floor((Date.now() - lastBackupAt) / 86400000))} 天前`}
        </p>
      </div>

      <div className="settings-card">
        <h3>数据导入</h3>
        <p className="settings-desc">
          选择之前导出的 CSV 文件,把账单导回账本。重复的记录会自动跳过,不会重复导入。
        </p>
        <button className="btn-secondary" onClick={handleImport} disabled={importing}>
          {importing ? '导入中...' : '选择 CSV 文件导入'}
        </button>
      </div>

      <div className="settings-card">
        <h3>数据还原</h3>
        <p className="settings-desc">
          选择之前备份的文件，把账本恢复成当时的数据。恢复前会自动备份当前数据，防止误操作。
        </p>
        <button className="btn-secondary" onClick={() => setConfirmOpen(true)} disabled={restoring}>
          {restoring ? '恢复中...' : '选择备份文件恢复'}
        </button>
      </div>

      {message && <p className={`message ${message.includes('成功') || message.startsWith('已') ? 'success' : 'error'}`}>{message}</p>}

      {confirmOpen && (
        <ConfirmDialog
          title="是否恢复备份？"
          message={'恢复备份会用备份文件里的数据替换当前所有账本数据。\n恢复前会自动保存一份当前数据的备份，请放心。'}
          confirmText="恢复"
          cancelText="取消"
          danger
          onConfirm={confirmRestore}
          onCancel={() => setConfirmOpen(false)}
        />
      )}
    </div>
  );
}
