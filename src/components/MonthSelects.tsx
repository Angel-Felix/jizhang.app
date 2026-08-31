interface MonthSelectsProps {
  /** YYYY-MM */
  value: string;
  onChange: (v: string) => void;
}

/** 年-月 两个下拉框(滚轮可滚动,响应快) */
export default function MonthSelects({ value, onChange }: MonthSelectsProps) {
  const fallback = new Date().toISOString().slice(0, 7);
  const parts = (value || fallback).split('-').map(Number);
  const y = parts[0];
  const m = parts[1];

  const currentYear = new Date().getFullYear();
  const years: number[] = [];
  for (let i = currentYear; i >= currentYear - 20; i--) years.push(i);

  return (
    <div className="month-selects">
      <select
        className="date-select"
        value={y}
        onChange={(e) => onChange(`${e.target.value}-${String(m).padStart(2, '0')}`)}
      >
        {years.map((yy) => (
          <option key={yy} value={yy}>{yy} 年</option>
        ))}
      </select>
      <select
        className="date-select"
        value={m}
        onChange={(e) => onChange(`${y}-${String(Number(e.target.value)).padStart(2, '0')}`)}
      >
        {Array.from({ length: 12 }, (_, i) => i + 1).map((mm) => (
          <option key={mm} value={mm}>{mm} 月</option>
        ))}
      </select>
    </div>
  );
}
