import type { PortableTool, Stats } from "../types";
import { categoryGradient, formatNumber, formatRelativeTime, formatSize } from "../utils";
import { StatCard } from "../components/StatCard";
import { IconBox, IconChart, IconWarning, IconZap } from "../components/icons";

interface StatsPageProps {
  stats: Stats;
  tools: PortableTool[];
}

export function StatsPage({ stats, tools }: StatsPageProps) {
  const avgLaunches = stats.totalTools ? stats.totalLaunches / stats.totalTools : 0;
  const maxLaunches = Math.max(1, ...stats.topTools.map((t) => t.launchCount));

  return (
    <>
      <div className="stat-grid">
        <StatCard
          icon={<IconZap size={22} />}
          label="累计启动"
          value={formatNumber(stats.totalLaunches)}
          tone="violet"
        />
        <StatCard
          icon={<IconChart size={22} />}
          label="平均启动次数"
          value={avgLaunches.toFixed(1)}
          tone="accent"
        />
        <StatCard
          icon={<IconBox size={22} />}
          label="分类数量"
          value={formatNumber(stats.categoryStats.length)}
          tone="success"
        />
        <StatCard
          icon={<IconWarning size={22} />}
          label="缺失文件"
          value={formatNumber(stats.missingCount)}
          tone="warning"
        />
      </div>

      <div className="grid-2">
        <div className="panel">
          <div className="panel-title">
            <IconZap size={17} /> 启动次数排行
            <span className="hint">Top {stats.topTools.length}</span>
          </div>
          {stats.topTools.length === 0 ? (
            <div className="list-meta" style={{ padding: "18px 12px" }}>
              暂无启动记录，统计数据会随着使用逐渐累积。
            </div>
          ) : (
            stats.topTools.map((t, i) => (
              <div className="bar-row" key={t.id}>
                <div className="bar-head">
                  <span className="name" style={{ display: "flex", alignItems: "center", gap: 9 }}>
                    <span className={`rank-num${i === 0 ? " top1" : i === 1 ? " top2" : i === 2 ? " top3" : ""}`}>
                      {i + 1}
                    </span>
                    {t.icon || "📦"} {t.name}
                  </span>
                  <span className="val">
                    {formatNumber(t.launchCount)} 次 · {formatRelativeTime(t.lastLaunchedAt)}
                  </span>
                </div>
                <div className="bar-track">
                  <div
                    className="bar-fill"
                    style={{
                      width: `${(t.launchCount / maxLaunches) * 100}%`,
                      background: categoryGradient(t.category),
                    }}
                  />
                </div>
              </div>
            ))
          )}
        </div>

        <div className="panel">
          <div className="panel-title">
            <IconChart size={17} /> 分类构成
            <span className="hint">按数量占比</span>
          </div>
          {stats.categoryStats.map((c) => {
            const percent = stats.totalTools ? (c.count / stats.totalTools) * 100 : 0;
            return (
              <div className="bar-row" key={c.category}>
                <div className="bar-head">
                  <span className="name">{c.category}</span>
                  <span className="val">
                    {c.count} 个 · {percent.toFixed(0)}% · 启动 {formatNumber(c.launches)} 次
                  </span>
                </div>
                <div className="bar-track">
                  <div
                    className="bar-fill"
                    style={{ width: `${percent}%`, background: categoryGradient(c.category) }}
                  />
                </div>
              </div>
            );
          })}
        </div>
      </div>

      <div className="panel">
        <div className="panel-title">
          <IconBox size={17} /> 数据明细
          <span className="hint">共 {tools.length} 条记录</span>
        </div>
        <div className="table-wrap">
          <table className="data-table">
            <thead>
              <tr>
                <th>名称</th>
                <th>分类</th>
                <th>版本</th>
                <th>大小</th>
                <th>启动次数</th>
                <th>最近启动</th>
                <th>添加时间</th>
                <th>状态</th>
              </tr>
            </thead>
            <tbody>
              {tools.map((t) => (
                <tr key={t.id}>
                  <td className="cell-name">
                    {t.icon || "📦"} {t.name}
                  </td>
                  <td>{t.category}</td>
                  <td>{t.version ? `v${t.version}` : "—"}</td>
                  <td>{formatSize(t.sizeMb)}</td>
                  <td>{formatNumber(t.launchCount)}</td>
                  <td>{formatRelativeTime(t.lastLaunchedAt)}</td>
                  <td>{formatRelativeTime(t.createdAt)}</td>
                  <td>
                    {t.exists ? (
                      <span className="badge ok">就绪</span>
                    ) : (
                      <span className="badge missing">缺失</span>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </>
  );
}
