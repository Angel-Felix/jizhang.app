import { useState } from 'react';

export const CATEGORY_ICONS = [
  '🐱', '🐶', '🐟', '🐦', '🌿', '🌸',
  '🍎', '🍚', '🍜', '☕', '🍰', '🍺', '🍷', '🥤',
  '✈️', '🚗', '🚌', '🚇', '🚲', '⛽',
  '🏠', '💡', '🔧', '🛒',
  '📱', '💻', '📷', '🎮', '🎬', '🎵', '⚽', '🏋️', '🎤', '🎨',
  '👶', '💊', '🏥', '💰', '🎁', '💄', '👗', '🧸',
  '🧳', '💼', '🧾', '⛺', '🎣', '🎓', '📚', '🧩', '📈', '↩️',
];

interface IconPickerProps {
  value: string;
  onChange: (icon: string) => void;
}

export default function IconPicker({ value, onChange }: IconPickerProps) {
  const [open, setOpen] = useState(false);

  return (
    <div className="icon-picker">
      <button
        type="button"
        className="icon-picker-btn"
        onClick={() => setOpen((v) => !v)}
        title="选择图标"
      >
        {value || '🙂'}
      </button>
      {open && (
        <>
          <div className="icon-picker-backdrop" onClick={() => setOpen(false)} />
          <div className="icon-picker-panel">
            <button
              type="button"
              className={`icon-option icon-option-none ${value === '' ? 'active' : ''}`}
              onClick={() => {
                onChange('');
                setOpen(false);
              }}
              title="无图标"
            >
              无
            </button>
            {CATEGORY_ICONS.map((ic) => (
              <button
                type="button"
                key={ic}
                className={`icon-option ${value === ic ? 'active' : ''}`}
                onClick={() => {
                  onChange(ic);
                  setOpen(false);
                }}
              >
                {ic}
              </button>
            ))}
          </div>
        </>
      )}
    </div>
  );
}
