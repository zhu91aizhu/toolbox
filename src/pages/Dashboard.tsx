import type { PortableTool, Stats } from "../types";
import { categoryGradient, formatNumber, formatRelativeTime, formatSize } from "../utils";
import { StatCard } from "../components/StatCard";
import {
  IconBox,
  IconClock,
  IconDrive,
  IconFolder,
  IconPlay,
  IconPlus,
  IconStar,
  IconWarning,
  IconZap,
} from "../components/icons";

interface DashboardProps {
  stats: Stats;
  onLaunch: (t: PortableTool) => void;
  onReveal: (t: PortableTool) => void;
  onAddClick: () => void;
  onGoTools: () => void;
}

export function Dashboard({ stats, onLaunch, onReveal, onAddClick, onGoTools }: DashboardProps) {
  const maxCount = Math.max(1, ...stats.categoryStats.map((c) => c.count));

  return (
    <>
      <div className="stat-grid">
        <StatCard
          icon={<IconBox size={22} />}
          label="工具总数"
          value={formatNumber(stats.totalTools)}
          tone="accent"
        />
        <StatCard
          icon={<IconZap size={22} />}
          label="累计启动次数"
          value={formatNumber(stats.totalLaunches)}
          tone="violet"
        />
        <StatCard
          icon={<IconStar size={22} />}
          label="收藏工具"
          value={formatNumber(stats.favoriteCount)}
          tone="warning"
        />
        <StatCard
          icon={<IconDrive size={22} />}
          label="占用空间"
          value={formatSize(stats.totalSizeMb)}
          tone="success"
        />
      </div>

      {stats.missingCount > 0 && (
        <div className="banner warning">
          <IconWarning size={17} />
          有 {stats.missingCount} 个工具的可执行文件已丢失或被移动，点击查看详情。
          <button className="btn btn-ghost btn-sm banner-action" onClick={onGoTools}>
            去处理
          </button>
        </div>
      )}

      {stats.totalTools === 0 ? (
        <div className="empty">
          <div className="emoji">🧰</div>
          <div className="title">开始构建你的便携工具库</div>
          <div className="desc">
            把散落在各处的绿色软件、便携应用统一登记管理：记录路径与版本，一键启动，
            自动统计使用情况。
          </div>
          <button className="btn btn-primary" onClick={onAddClick}>
            <IconPlus size={16} /> 添加第一个工具
          </button>
        </div>
      ) : (
        <div className="grid-2">
          <div className="panel">
            <div className="panel-title">
              <IconClock size={17} /> 最近使用
              <button className="btn btn-ghost btn-sm hint" onClick={onGoTools}>
                查看全部
              </button>
            </div>
            {stats.recentTools.length === 0 ? (
              <div className="list-meta" style={{ padding: "18px 12px" }}>
                还没有启动记录，去工具库启动一个工具试试。
              </div>
            ) : (
              stats.recentTools.map((t) => (
                <div className="list-row" key={t.id}>
                  <div className="tool-avatar" style={{ background: categoryGradient(t.category) }}>
                    {t.icon || "📦"}
                  </div>
                  <div className="list-main">
                    <div className="list-name">{t.name}</div>
                    <div className="list-meta">
                      {t.category} · {formatRelativeTime(t.lastLaunchedAt)} · 启动{" "}
                      {formatNumber(t.launchCount)} 次
                    </div>
                  </div>
                  <button className="icon-btn" title="打开所在位置" onClick={() => onReveal(t)}>
                    <IconFolder size={15} />
                  </button>
                  <button className="btn btn-primary btn-sm" onClick={() => onLaunch(t)}>
                    <IconPlay size={13} /> 启动
                  </button>
                </div>
              ))
            )}
          </div>

          <div className="panel">
            <div className="panel-title">
              <IconBox size={17} /> 分类分布
              <span className="hint">共 {stats.categoryStats.length} 个分类</span>
            </div>
            {stats.categoryStats.map((c) => (
              <div className="bar-row" key={c.category}>
                <div className="bar-head">
                  <span className="name">{c.category}</span>
                  <span className="val">
                    {c.count} 个 · {formatSize(c.sizeMb)}
                  </span>
                </div>
                <div className="bar-track">
                  <div
                    className="bar-fill"
                    style={{
                      width: `${(c.count / maxCount) * 100}%`,
                      background: categoryGradient(c.category),
                    }}
                  />
                </div>
              </div>
            ))}
          </div>
        </div>
      )}
    </>
  );
}
