import type { PortableTool } from "../types";
import { categoryGradient, formatCompactTime, formatDateTime, formatSize } from "../utils";
import {
  IconClock,
  IconDrive,
  IconEdit,
  IconFolder,
  IconPlay,
  IconStar,
  IconTrash,
  IconZap,
} from "./icons";

interface ToolCardProps {
  tool: PortableTool;
  onLaunch: (t: PortableTool) => void;
  onReveal: (t: PortableTool) => void;
  onEdit: (t: PortableTool) => void;
  onDelete: (t: PortableTool) => void;
  onToggleFavorite: (t: PortableTool) => void;
}

export function ToolCard({
  tool,
  onLaunch,
  onReveal,
  onEdit,
  onDelete,
  onToggleFavorite,
}: ToolCardProps) {
  return (
    <div className="tool-card">
      <div className="tool-card-head">
        <div className="tool-card-icon" style={{ background: categoryGradient(tool.category) }}>
          {tool.icon || "📦"}
        </div>
        <div style={{ flex: 1, minWidth: 0 }}>
          <div className="tool-card-name">{tool.name}</div>
          <div className="tool-card-cat">{tool.category}</div>
        </div>
        <div className="tool-card-actions">
          <button
            className={`icon-btn${tool.favorite ? " starred" : ""}`}
            title={tool.favorite ? "取消收藏" : "收藏"}
            onClick={() => onToggleFavorite(tool)}
          >
            <IconStar size={16} />
          </button>
          <button className="icon-btn" title="编辑" onClick={() => onEdit(tool)}>
            <IconEdit size={16} />
          </button>
          <button className="icon-btn danger" title="删除" onClick={() => onDelete(tool)}>
            <IconTrash size={16} />
          </button>
        </div>
      </div>

      <div className="tag-row">
        {tool.version && <span className="badge version">v{tool.version}</span>}
        {tool.exists ? (
          <span className="badge ok">就绪</span>
        ) : (
          <span className="badge missing">文件缺失</span>
        )}
        {tool.runAsAdmin && (
          <span className="badge admin" title="启动时以管理员身份运行（UAC）">
            管理员
          </span>
        )}
        {tool.tags.slice(0, 3).map((tag) => (
          <span className="tag" key={tag}>
            #{tag}
          </span>
        ))}
      </div>

      {tool.description && <div className="tool-card-desc">{tool.description}</div>}

      <div className="path-chip" title={tool.exePath}>
        <span>{tool.exePath}</span>
        <button className="icon-btn" title="打开所在位置" onClick={() => onReveal(tool)}>
          <IconFolder size={15} />
        </button>
      </div>

      <div className="tool-card-footer">
        <div className="stat-mini" title={`启动 ${tool.launchCount} 次`}>
          <IconZap size={13} />
          <span className="stat-text">{tool.launchCount} 次</span>
        </div>
        <div className="stat-mini" title={formatDateTime(tool.lastLaunchedAt)}>
          <IconClock size={13} />
          <span className="stat-text">{formatCompactTime(tool.lastLaunchedAt)}</span>
        </div>
        <div className="stat-mini" title={formatSize(tool.sizeMb)}>
          <IconDrive size={13} />
          <span className="stat-text">{formatSize(tool.sizeMb)}</span>
        </div>
        <div className="actions">
          <button
            className="btn btn-primary btn-sm"
            disabled={!tool.exists}
            title={tool.runAsAdmin ? "以管理员身份启动（UAC）" : "启动工具"}
            style={tool.exists ? undefined : { opacity: 0.5, cursor: "not-allowed" }}
            onClick={() => onLaunch(tool)}
          >
            <IconPlay size={13} /> 启动
          </button>
        </div>
      </div>
    </div>
  );
}
