import { useState, useEffect, useMemo } from 'react';
import { invoke } from '@tauri-apps/api/core';
import {
  PieChart,
  Pie,
  Cell,
  Tooltip,
  ResponsiveContainer,
  Legend,
  BarChart,
  Bar,
  LineChart,
  Line,
  XAxis,
  YAxis,
  CartesianGrid,
} from 'recharts';
import MonthSelects from './MonthSelects';
import DatePicker from './DatePicker';

interface CategoryStat {
  category_l1: string;
  total: number;
  percentage: number;
  count: number;
}

// 分类配色（经过色觉安全验证的固定色序,浅色/深色各一套）
const LIGHT_SERIES = [
  '#2a78d6', '#eb6834', '#1baf7a', '#eda100',
  '#e87ba4', '#008300', '#4a3aa7', '#e34948',
];
const DARK_SERIES = [
  '#3987e5', '#d95926', '#199e70', '#c98500',
  '#d55181', '#008300', '#9085e9', '#e66767',
];
const MAX_SLICES = 7;

interface StatisticsProps {
  /** 数据刷新信号(记账/删除等变动后 +1) */
  refreshTick: number;
  /** 当前生效的主题(light/dark),用于图表配色 */
  theme: string;
  /** 主页默认视图(显示设置里可调) */
  initialScope: 'day' | 'month' | 'year';
}

interface MonthOverview {
  total: number;
  income: number;
  balance: number;
  netWorth: number;
  count: number;
}

export default function Statistics({ refreshTick, theme, initialScope }: StatisticsProps) {
  const [scope, setScope] = useState<'day' | 'month' | 'year'>(initialScope);

  // 主页默认视图变化时(启动加载/设置应用)同步
  useEffect(() => {
    setScope(initialScope);
  }, [initialScope]);

  const [data, setData] = useState<CategoryStat[]>([]);
  const [trend, setTrend] = useState<{ month: string; total: number; income: number }[]>([]);
  const [netTrend, setNetTrend] = useState<{ month: string; net: number }[]>([]);
  const [dailyTrend, setDailyTrend] = useState<{ day: string; total: number }[]>([]);
  const [overview, setOverview] = useState<MonthOverview | null>(null);
  const [month, setMonth] = useState(new Date().toISOString().slice(0, 7));
  const [date, setDate] = useState(() => new Date().toISOString().split('T')[0]);
  const [year, setYear] = useState(() => String(new Date().getFullYear()));
  const [loading, setLoading] = useState(false);

  // 年份下拉选项(近 21 年)
  const yearOptions: number[] = [];
  {
    const currentYear = new Date().getFullYear();
    for (let i = currentYear; i >= currentYear - 20; i--) yearOptions.push(i);
  }

  useEffect(() => {
    const loadStats = async () => {
      setLoading(true);
      try {
        if (scope === 'day') {
          const m = date.slice(0, 7);
          const [stats, trendData, daily] = await Promise.all([
            invoke<CategoryStat[]>('get_category_stats', { month: m, date }),
            invoke<{ month: string; total: number; income: number }[]>('get_monthly_trend', { months: 6 }),
            invoke<MonthOverview>('get_monthly_stats', { month: m, date }),
          ]);
          setData(stats);
          setTrend(trendData);
          setOverview(daily);
        } else if (scope === 'month') {
          const [stats, trendData, netData, dayData, monthly] = await Promise.all([
            invoke<CategoryStat[]>('get_category_stats', { month }),
            invoke<{ month: string; total: number; income: number }[]>('get_monthly_trend', { months: 6 }),
            invoke<{ month: string; net: number }[]>('get_net_worth_trend', { months: 12 }),
            invoke<{ day: string; total: number }[]>('get_daily_trend', { month }),
            invoke<MonthOverview>('get_monthly_stats', { month }),
          ]);
          setData(stats);
          setTrend(trendData);
          setNetTrend(netData);
          setDailyTrend(dayData);
          setOverview(monthly);
        } else {
          const [stats, trendData, netData, yearly] = await Promise.all([
            invoke<CategoryStat[]>('get_category_stats_year', { year }),
            invoke<{ month: string; total: number; income: number }[]>('get_yearly_trend', { years: 6 }),
            invoke<{ month: string; net: number }[]>('get_net_worth_trend', { months: 60 }),
            invoke<MonthOverview>('get_yearly_stats', { year }),
          ]);
          setData(stats);
          setTrend(trendData);
          setNetTrend(netData);
          setOverview(yearly);
        }
      } catch (err) {
        console.error('加载统计失败:', err);
      } finally {
        setLoading(false);
      }
    };
    loadStats();
  }, [scope, month, year, date, refreshTick]);

  // 补齐最近 6 个月/6 年(无记录的补 0)
  const trendSeries = useMemo(() => {
    const expenseMap = new Map(trend.map((t) => [t.month, t.total]));
    const incomeMap = new Map(trend.map((t) => [t.month, t.income]));
    const now = new Date();
    const out: { month: string; total: number; income: number }[] = [];
    if (scope === 'year') {
      for (let i = 5; i >= 0; i--) {
        const y = now.getFullYear() - i;
        out.push({
          month: `${y}年`,
          total: expenseMap.get(String(y)) ?? 0,
          income: incomeMap.get(String(y)) ?? 0,
        });
      }
    } else {
      for (let i = 5; i >= 0; i--) {
        const d = new Date(now.getFullYear(), now.getMonth() - i, 1);
        const key = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}`;
        out.push({
          month: `${d.getMonth() + 1}月`,
          total: expenseMap.get(key) ?? 0,
          income: incomeMap.get(key) ?? 0,
        });
      }
    }
    return out;
  }, [trend, scope]);

  // 净资产走势(补齐空月)
  const netSeries = useMemo(() => {
    const map = new Map(netTrend.map((t) => [t.month, t.net]));
    const now = new Date();
    const out: { month: string; net: number }[] = [];
    for (let i = 11; i >= 0; i--) {
      const d = new Date(now.getFullYear(), now.getMonth() - i, 1);
      const key = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}`;
      out.push({ month: `${d.getMonth() + 1}月`, net: map.get(key) ?? null as unknown as number });
    }
    // 空月份用前一个值连接(净资产是累计值)
    let last: number | null = null;
    for (const p of out) {
      if (p.net === null) {
        p.net = last ?? 0;
      } else {
        last = p.net;
      }
    }
    return out;
  }, [netTrend]);

  // 每日支出(补齐当月所有天;标记周末)
  const dailySeries = useMemo(() => {
    const map = new Map(dailyTrend.map((t) => [t.day, t.total]));
    const y = Number(month.slice(0, 4));
    const m = Number(month.slice(5, 7));
    const daysInMonth = new Date(y, m, 0).getDate();
    const out: { day: string; total: number; isWeekend: boolean }[] = [];
    for (let i = 1; i <= daysInMonth; i++) {
      const weekday = new Date(y, m - 1, i).getDay();
      out.push({
        day: `${i}`,
        total: map.get(String(i).padStart(2, '0')) ?? 0,
        isWeekend: weekday === 0 || weekday === 6,
      });
    }
    return out;
  }, [dailyTrend, month]);

  // 日 -> 星期几
  const weekdayLabel = (day: string) => {
    const y = Number(month.slice(0, 4));
    const m = Number(month.slice(5, 7));
    const names = ['周日', '周一', '周二', '周三', '周四', '周五', '周六'];
    return names[new Date(y, m - 1, Number(day)).getDay()];
  };

  const total = data.reduce((sum, d) => sum + d.total, 0);
  const isDark = theme === 'dark';
  const SERIES_COLORS = isDark ? DARK_SERIES : LIGHT_SERIES;
  const FOLD_COLOR = isDark ? '#383835' : '#c3c2b7';
  const expenseColor = isDark ? '#d95926' : '#eb6834';
  const incomeColor = isDark ? '#199e70' : '#1baf7a';
  const netColor = isDark ? '#3987e5' : '#2a78d6';
  const dayColor = isDark ? '#3987e5' : '#2a78d6';
  const weekendColor = isDark ? '#d95926' : '#eb6834';
  const gridColor = isDark ? '#2c2c2a' : '#e1e0d9';
  const tooltipStyle: React.CSSProperties = {
    borderRadius: 8,
    border: isDark ? '1px solid rgba(255, 255, 255, 0.10)' : '1px solid rgba(11, 11, 11, 0.08)',
    fontSize: 13,
    background: isDark ? '#1a1a19' : '#fcfcfb',
    color: isDark ? '#ffffff' : '#0b0b0b',
    boxShadow: '0 8px 24px rgba(11, 11, 11, 0.10)',
  };

  // 环形图：取金额最大的前 7 类，其余合并为「其他」
  const sorted = [...data].filter((d) => d.total > 0).sort((a, b) => b.total - a.total);
  const top = sorted.slice(0, MAX_SLICES);
  const rest = sorted.slice(MAX_SLICES);
  const chartData = [...top];
  if (rest.length > 0) {
    chartData.push({
      category_l1: '其他',
      total: rest.reduce((s, d) => s + d.total, 0),
      percentage: rest.reduce((s, d) => s + d.percentage, 0),
      count: rest.reduce((s, d) => s + d.count, 0),
    });
  }

  return (
    <div className="statistics">
      <div className="section-header">
        <h2>主页</h2>
        <div className="header-controls">
          <div className="seg-group scope-seg">
            <button
              className={`seg-btn ${scope === 'day' ? 'active' : ''}`}
              onClick={() => setScope('day')}
            >
              日
            </button>
            <button
              className={`seg-btn ${scope === 'month' ? 'active' : ''}`}
              onClick={() => setScope('month')}
            >
              月
            </button>
            <button
              className={`seg-btn ${scope === 'year' ? 'active' : ''}`}
              onClick={() => setScope('year')}
            >
              年
            </button>
          </div>
          {scope === 'day' && <DatePicker value={date} onChange={setDate} />}
          {scope === 'month' && <MonthSelects value={month} onChange={setMonth} />}
          {scope === 'year' && (
            <select
              className="date-select year-select"
              value={year}
              onChange={(e) => setYear(e.target.value)}
            >
              {yearOptions.map((yy) => (
                <option key={yy} value={yy}>{yy} 年</option>
              ))}
            </select>
          )}
        </div>
      </div>

      {loading ? (
        <p className="loading">加载中...</p>
      ) : data.length === 0 ? (
        <div className="empty-state">
          <p>本月暂无数据</p>
        </div>
      ) : (
        <>
          {overview && (
            <div className="stats-cards stats-cards-5">
              <div className="stat-card">
                <div className="stat-value income">¥{overview.income.toLocaleString()}</div>
                <div className="stat-label">
                  {scope === 'day' ? '当日收入' : scope === 'month' ? '本月收入' : '本年收入'}
                </div>
              </div>
              <div className="stat-card">
                <div className="stat-value">¥{overview.total.toLocaleString()}</div>
                <div className="stat-label">
                  {scope === 'day' ? '当日支出' : scope === 'month' ? '本月支出' : '本年支出'}
                </div>
              </div>
              <div className="stat-card">
                <div className={`stat-value ${overview.balance >= 0 ? 'income' : 'negative'}`}>
                  {overview.balance < 0 ? '-' : ''}¥{Math.abs(overview.balance).toLocaleString()}
                </div>
                <div className="stat-label">结余</div>
              </div>
              <div className="stat-card">
                <div className="stat-value">
                  {overview.income > 0
                    ? `${((overview.balance / overview.income) * 100).toFixed(1)}%`
                    : '—'}
                </div>
                <div className="stat-label">储蓄率</div>
              </div>
              <div className="stat-card">
                <div className={`stat-value ${overview.netWorth >= 0 ? 'income' : 'negative'}`}>
                  {overview.netWorth < 0 ? '-' : ''}¥{Math.abs(overview.netWorth).toLocaleString()}
                </div>
                <div className="stat-label">净资产(累计)</div>
              </div>
            </div>
          )}

          <div className="chart-container trend-container">
            <div className="trend-title">
              收支对比（{scope === 'year' ? '近 6 年' : '近 6 个月'}）
            </div>
            <div className="trend-wrap">
              <ResponsiveContainer width="100%" height="100%">
                <BarChart data={trendSeries} margin={{ top: 8, right: 10, bottom: 0, left: 0 }} barGap={4}>
                  <CartesianGrid strokeDasharray="3 3" vertical={false} stroke={gridColor} />
                  <XAxis dataKey="month" tick={{ fontSize: 11.5, fill: '#898781' }} axisLine={false} tickLine={false} />
                  <YAxis tick={{ fontSize: 11.5, fill: '#898781' }} axisLine={false} tickLine={false} width={54} tickFormatter={(v) => `¥${v}`} />
                  <Tooltip
                    formatter={(value, name) => [`¥${Number(value).toFixed(2)}`, name]}
                    contentStyle={tooltipStyle}
                    cursor={{ fill: isDark ? 'rgba(255, 255, 255, 0.04)' : 'rgba(11, 11, 11, 0.04)' }}
                  />
                  <Legend
                    iconType="circle"
                    iconSize={8}
                    formatter={(value) => (
                      <span style={{ color: isDark ? '#c3c2b7' : '#52514e', fontSize: 12.5 }}>
                        {value}
                      </span>
                    )}
                  />
                  <Bar dataKey="total" name="支出" fill={expenseColor} radius={[3, 3, 0, 0]} maxBarSize={22} />
                  <Bar dataKey="income" name="收入" fill={incomeColor} radius={[3, 3, 0, 0]} maxBarSize={22} />
                </BarChart>
              </ResponsiveContainer>
            </div>
          </div>

          <div className="chart-container trend-container">
            <div className="trend-title">净资产走势（近 12 个月）</div>
            <div className="trend-wrap">
              <ResponsiveContainer width="100%" height="100%">
                <LineChart data={netSeries} margin={{ top: 8, right: 10, bottom: 0, left: 0 }}>
                  <CartesianGrid strokeDasharray="3 3" vertical={false} stroke={gridColor} />
                  <XAxis dataKey="month" tick={{ fontSize: 11.5, fill: '#898781' }} axisLine={false} tickLine={false} />
                  <YAxis tick={{ fontSize: 11.5, fill: '#898781' }} axisLine={false} tickLine={false} width={54} tickFormatter={(v) => `¥${v}`} />
                  <Tooltip formatter={(value) => `¥${Number(value).toFixed(2)}`} contentStyle={tooltipStyle} />
                  <Line type="monotone" dataKey="net" stroke={netColor} strokeWidth={2} dot={false} activeDot={{ r: 4 }} />
                </LineChart>
              </ResponsiveContainer>
            </div>
          </div>

          {scope === 'month' && (
            <div className="chart-container trend-container">
              <div className="trend-title">每日支出（本月）</div>
              <div className="trend-wrap">
                <ResponsiveContainer width="100%" height="100%">
                  <BarChart data={dailySeries} margin={{ top: 8, right: 10, bottom: 0, left: 0 }}>
                    <CartesianGrid strokeDasharray="3 3" vertical={false} stroke={gridColor} />
                    <XAxis dataKey="day" tick={{ fontSize: 11, fill: '#898781' }} axisLine={false} tickLine={false} interval={2} />
                    <YAxis tick={{ fontSize: 11.5, fill: '#898781' }} axisLine={false} tickLine={false} width={54} tickFormatter={(v) => `¥${v}`} />
                    <Tooltip
                      formatter={(value) => `¥${Number(value).toFixed(2)}`}
                      labelFormatter={(d) => `${d} 日 · ${weekdayLabel(String(d))}`}
                      contentStyle={tooltipStyle}
                      cursor={{ fill: isDark ? 'rgba(255, 255, 255, 0.04)' : 'rgba(11, 11, 11, 0.04)' }}
                    />
                    <Bar dataKey="total" radius={[3, 3, 0, 0]} maxBarSize={14}>
                      {dailySeries.map((d, i) => (
                        <Cell key={i} fill={d.isWeekend ? weekendColor : dayColor} />
                      ))}
                    </Bar>
                  </BarChart>
                </ResponsiveContainer>
              </div>
            </div>
          )}

          <div className="chart-container">
            <div className="donut-wrap">
              <ResponsiveContainer width="100%" height="100%">
                <PieChart>
                  <Pie
                    data={chartData}
                    dataKey="total"
                    nameKey="category_l1"
                    cx="50%"
                    cy="50%"
                    innerRadius={72}
                    outerRadius={104}
                    paddingAngle={2}
                  >
                    {chartData.map((_, idx) => (
                      <Cell
                        key={idx}
                        fill={
                          rest.length > 0 && idx === chartData.length - 1
                            ? FOLD_COLOR
                            : SERIES_COLORS[idx % SERIES_COLORS.length]
                        }
                      />
                    ))}
                  </Pie>
                  <Tooltip
                    formatter={(value) => `¥${Number(value).toFixed(2)}`}
                    contentStyle={{
                      borderRadius: 8,
                      border: isDark
                        ? '1px solid rgba(255, 255, 255, 0.10)'
                        : '1px solid rgba(11, 11, 11, 0.08)',
                      fontSize: 13,
                      background: isDark ? '#1a1a19' : '#fcfcfb',
                      color: isDark ? '#ffffff' : '#0b0b0b',
                      boxShadow: '0 8px 24px rgba(11, 11, 11, 0.10)',
                    }}
                  />
                  <Legend
                    iconType="circle"
                    iconSize={8}
                    formatter={(value) => (
                      <span style={{ color: isDark ? '#c3c2b7' : '#52514e', fontSize: 12.5 }}>
                        {value}
                      </span>
                    )}
                  />
                </PieChart>
              </ResponsiveContainer>
            </div>
            <div className="donut-total">
              <span className="donut-total-label">
                {scope === 'day' ? '当日总支出' : scope === 'month' ? '本月总支出' : '本年总支出'}
              </span>
              <span className="donut-total-value">¥{total.toFixed(2)}</span>
            </div>
          </div>

          <div className="category-table-wrap">
            <table className="category-table">
              <thead>
                <tr>
                  <th>分类</th>
                  <th>金额</th>
                  <th>占比</th>
                  <th>笔数</th>
                </tr>
              </thead>
              <tbody>
                {data.map((d) => (
                  <tr key={d.category_l1}>
                    <td>{d.category_l1}</td>
                    <td className="amount">¥{d.total.toFixed(2)}</td>
                    <td>
                      <div className="percent-bar-wrap">
                        <div
                          className="percent-bar"
                          style={{ width: `${d.percentage}%` }}
                        />
                        <span>{d.percentage}%</span>
                      </div>
                    </td>
                    <td>{d.count} 笔</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>

          <div className="total-row">
            合计：<strong>¥{total.toFixed(2)}</strong>
          </div>
        </>
      )}
    </div>
  );
}
