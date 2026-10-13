import type { PageId } from "../App";
import { IconBox, IconChart, IconDashboard, IconGear, IconToolbox } from "./icons";

interface SidebarProps {
  page: PageId;
  onPageChange: (p: PageId) => void;
  toolCount: number;
  missingCount: number;
}

const NAV: Array<{ id: PageId; label: string; Icon: typeof IconDashboard }> = [
  { id: "dashboard", label: "仪表盘", Icon: IconDashboard },
  { id: "tools", label: "工具库", Icon: IconBox },
  { id: "stats", label: "数据统计", Icon: IconChart },
  { id: "settings", label: "设置", Icon: IconGear },
];

export function Sidebar({ page, onPageChange, toolCount, missingCount }: SidebarProps) {
  return (
    <aside className="sidebar">
      <div className="brand">
        <div className="brand-logo">
          <IconToolbox size={22} />
        </div>
        <div>
          <div className="brand-name">便携工具箱</div>
          <div className="brand-sub">mzxtoolbox</div>
        </div>
      </div>
      <nav className="nav">
        {NAV.map(({ id, label, Icon }) => (
          <button
            key={id}
            className={`nav-item${page === id ? " active" : ""}`}
            onClick={() => onPageChange(id)}
          >
            <Icon size={18} />
            {label}
            {id === "tools" && missingCount > 0 && (
              <span className="nav-badge">{missingCount}</span>
            )}
          </button>
        ))}
      </nav>
      <div className="sidebar-footer">
        <span className="dot" />
        已收录 {toolCount} 个工具 · 数据本地存储
      </div>
    </aside>
  );
}
