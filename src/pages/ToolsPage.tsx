import { useMemo, useState } from "react";
import type { PortableTool } from "../types";
import { ToolCard } from "../components/ToolCard";
import { IconPlus, IconRefresh, IconSearch } from "../components/icons";

interface ToolsPageProps {
  tools: PortableTool[];
  loading: boolean;
  onRefresh: () => void;
  onLaunch: (t: PortableTool) => void;
  onReveal: (t: PortableTool) => void;
  onEdit: (t: PortableTool) => void;
  onDelete: (t: PortableTool) => void;
  onToggleFavorite: (t: PortableTool) => void;
  onAddClick: () => void;
}

type SortKey = "created" | "name" | "launches" | "recent";

const SORT_OPTIONS: Array<{ value: SortKey; label: string }> = [
  { value: "created", label: "最近添加" },
  { value: "name", label: "名称" },
  { value: "launches", label: "启动次数" },
  { value: "recent", label: "最近使用" },
];

export function ToolsPage({
  tools,
  loading,
  onRefresh,
  onLaunch,
  onReveal,
  onEdit,
  onDelete,
  onToggleFavorite,
  onAddClick,
}: ToolsPageProps) {
  const [query, setQuery] = useState("");
  const [category, setCategory] = useState("全部");
  const [sort, setSort] = useState<SortKey>("created");

  const categories = useMemo(() => {
    const map = new Map<string, number>();
    for (const t of tools) map.set(t.category, (map.get(t.category) ?? 0) + 1);
    return Array.from(map.entries()).sort((a, b) => b[1] - a[1]);
  }, [tools]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    const list = tools.filter((t) => {
      if (category !== "全部" && t.category !== category) return false;
      if (!q) return true;
      return (
        t.name.toLowerCase().includes(q) ||
        t.exePath.toLowerCase().includes(q) ||
        t.description.toLowerCase().includes(q) ||
        t.tags.some((tag) => tag.toLowerCase().includes(q))
      );
    });
    const sorted = [...list];
    sorted.sort((a, b) => {
      switch (sort) {
        case "name":
          return a.name.localeCompare(b.name, "zh-CN");
        case "launches":
          return b.launchCount - a.launchCount;
        case "recent":
          return (b.lastLaunchedAt ?? 0) - (a.lastLaunchedAt ?? 0);
        default:
          return b.createdAt - a.createdAt;
      }
    });
    return sorted;
  }, [tools, query, category, sort]);

  return (
    <>
      <div className="toolbar">
        <div className="search-box">
          <span className="search-icon">
            <IconSearch size={16} />
          </span>
          <input
            className="search-input"
            placeholder="搜索名称、路径、描述或标签…"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
          />
        </div>
        <select className="select" value={sort} onChange={(e) => setSort(e.target.value as SortKey)}>
          {SORT_OPTIONS.map((o) => (
            <option key={o.value} value={o.value}>
              排序：{o.label}
            </option>
          ))}
        </select>
        <button
          className={`btn-refresh${loading ? " spinning" : ""}`}
          onClick={onRefresh}
          disabled={loading}
          title="刷新列表"
          aria-label="刷新列表"
        >
          <IconRefresh size={16} />
        </button>
      </div>

      {tools.length > 0 && (
        <div className="chip-row">
          <button
            className={`chip${category === "全部" ? " active" : ""}`}
            onClick={() => setCategory("全部")}
          >
            全部<span className="count">{tools.length}</span>
          </button>
          {categories.map(([name, count]) => (
            <button
              key={name}
              className={`chip${category === name ? " active" : ""}`}
              onClick={() => setCategory(name)}
            >
              {name}
              <span className="count">{count}</span>
            </button>
          ))}
        </div>
      )}

      {loading && (
        <div className="result-loading">
          <div className="spinner" />
          正在加载工具列表…
        </div>
      )}

      {filtered.length === 0 ? (
        <div className="empty">
          <div className="emoji">{tools.length === 0 ? "📂" : "🔍"}</div>
          <div className="title">{tools.length === 0 ? "工具库还是空的" : "没有匹配的工具"}</div>
          <div className="desc">
            {tools.length === 0
              ? "手动登记你的第一个便携软件，名称、路径、分类，十几秒完成。"
              : "换个关键词，或清除分类筛选再试试。"}
          </div>
          {tools.length === 0 && (
            <button className="btn btn-primary" onClick={onAddClick}>
              <IconPlus size={16} /> 添加工具
            </button>
          )}
        </div>
      ) : (
        <div className="tool-grid">
          {filtered.map((t) => (
            <ToolCard
              key={t.id}
              tool={t}
              onLaunch={onLaunch}
              onReveal={onReveal}
              onEdit={onEdit}
              onDelete={onDelete}
              onToggleFavorite={onToggleFavorite}
            />
          ))}
        </div>
      )}
    </>
  );
}
