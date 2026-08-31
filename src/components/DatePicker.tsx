interface DatePickerProps {
  /** YYYY-MM-DD */
  value: string;
  onChange: (v: string) => void;
}

export default function DatePicker({ value, onChange }: DatePickerProps) {
  const fallback = new Date().toISOString().split('T')[0];
  const parts = (value || fallback).split('-').map(Number);
  const y = parts[0];
  const m = parts[1];
  const d = parts[2];

  const currentYear = new Date().getFullYear();
  const years: number[] = [];
  for (let i = currentYear + 1; i >= currentYear - 20; i--) years.push(i);

  const daysInMonth = new Date(y, m, 0).getDate();
  const days: number[] = [];
  for (let i = 1; i <= daysInMonth; i++) days.push(i);

  const update = (ny: number, nm: number, nd: number) => {
    const maxDay = new Date(ny, nm, 0).getDate();
    const day = Math.min(nd, maxDay);
    onChange(`${ny}-${String(nm).padStart(2, '0')}-${String(day).padStart(2, '0')}`);
  };

  const shiftDay = (delta: number) => {
    const base = new Date(y, m - 1, d);
    base.setDate(base.getDate() + delta);
    onChange(
      `${base.getFullYear()}-${String(base.getMonth() + 1).padStart(2, '0')}-${String(base.getDate()).padStart(2, '0')}`
    );
  };

  return (
    <div className="date-selects">
      <button
        type="button"
        className="btn-secondary date-nav"
        onClick={() => shiftDay(-1)}
        title="上一天"
      >
        ‹
      </button>
      <select
        className="date-select date-year"
        value={y}
        onChange={(e) => update(Number(e.target.value), m, d)}
      >
        {years.map((yy) => (
          <option key={yy} value={yy}>{yy} 年</option>
        ))}
      </select>
      <select
        className="date-select"
        value={m}
        onChange={(e) => update(y, Number(e.target.value), d)}
      >
        {Array.from({ length: 12 }, (_, i) => i + 1).map((mm) => (
          <option key={mm} value={mm}>{mm} 月</option>
        ))}
      </select>
      <select
        className="date-select"
        value={d}
        onChange={(e) => update(y, m, Number(e.target.value))}
      >
        {days.map((dd) => (
          <option key={dd} value={dd}>{dd} 日</option>
        ))}
      </select>
      <button
        type="button"
        className="btn-secondary date-nav"
        onClick={() => shiftDay(1)}
        title="下一天"
      >
        ›
      </button>
    </div>
  );
}
