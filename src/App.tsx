import { useCallback, useEffect, useRef, useState } from "react";
import { open as openFileDialog, save as saveFileDialog } from "@tauri-apps/plugin-dialog";
import { Sidebar } from "./components/Sidebar";
import { ToastStack } from "./components/Toast";
import { ConfirmDialog } from "./components/ConfirmDialog";
import { ToolFormModal } from "./components/ToolFormModal";
import { Dashboard } from "./pages/Dashboard";
import { ToolsPage } from "./pages/ToolsPage";
import { StatsPage } from "./pages/StatsPage";
import { SettingsPage } from "./pages/SettingsPage";
import { IconPlus } from "./components/icons";
import * as api from "./api";
import type { PortableTool, Stats, ToolInput, ToastItem, ToastType } from "./types";

export type PageId = "dashboard" | "tools" | "stats" | "settings";

const PAGE_META: Record<PageId, { title: string; subtitle: string }> = {
  dashboard: { title: "仪表盘", subtitle: "便携软件库总览与最近动态" },
  tools: { title: "工具库", subtitle: "登记、检索并启动你的便携软件" },
  stats: { title: "数据统计", subtitle: "使用行为与数据构成分析" },
  settings: { title: "设置", subtitle: "数据备份、导入与应用信息" },
};

export default function App() {
  const [page, setPage] = useState<PageId>("dashboard");
  const [tools, setTools] = useState<PortableTool[]>([]);
  const [stats, setStats] = useState<Stats | null>(null);
  const [dataPath, setDataPath] = useState("");
  const [toasts, setToasts] = useState<ToastItem[]>([]);
  const [formOpen, setFormOpen] = useState(false);
  const [editing, setEditing] = useState<PortableTool | null>(null);
  const [deleteTarget, setDeleteTarget] = useState<PortableTool | null>(null);
  const [loading, setLoading] = useState(true);
  const toastIdRef = useRef(1);

  const notify = useCallback((type: ToastType, text: string) => {
    const id = toastIdRef.current++;
    setToasts((ts) => [...ts, { id, type, text }]);
    setTimeout(() => setToasts((ts) => ts.filter((t) => t.id !== id)), 3200);
  }, []);

  const refresh = useCallback(async () => {
    setLoading(true);
    try {
      const overview = await api.loadOverview();
      setTools(overview.tools);
      setStats(overview.stats);
    } catch (e) {
      notify("error", `加载数据失败：${String(e)}`);
    } finally {
      setLoading(false);
    }
  }, [notify]);

  useEffect(() => {
    refresh();
    api.dataFilePath().then(setDataPath).catch(() => {});
  }, [refresh]);

  const openAdd = () => {
    setEditing(null);
    setFormOpen(true);
  };

  const openEdit = (t: PortableTool) => {
    setEditing(t);
    setFormOpen(true);
  };

  const handleSave = async (input: ToolInput) => {
    if (editing) {
      await api.updateTool(editing.id, input);
      notify("success", `已更新「${input.name}」`);
    } else {
      await api.addTool(input);
      notify("success", `已添加「${input.name}」`);
    }
    await refresh();
  };

  const handleLaunch = async (t: PortableTool) => {
    try {
      await api.launchTool(t.id);
      notify("success", `已启动 ${t.name}`);
      refresh();
    } catch (e) {
      notify("error", String(e));
    }
  };

  const handleReveal = async (t: PortableTool) => {
    try {
      await api.revealTool(t.id);
    } catch (e) {
      notify("error", String(e));
    }
  };

  const handleToggleFavorite = async (t: PortableTool) => {
    try {
      await api.toggleFavorite(t.id);
      refresh();
    } catch (e) {
      notify("error", String(e));
    }
  };

  const confirmDelete = async () => {
    if (!deleteTarget) return;
    try {
      await api.deleteTool(deleteTarget.id);
      notify("success", `已删除「${deleteTarget.name}」`);
      refresh();
    } catch (e) {
      notify("error", String(e));
    } finally {
      setDeleteTarget(null);
    }
  };

  const handleExport = async () => {
    const path = await saveFileDialog({
      defaultPath: "mzxtoolbox-backup.json",
      filters: [{ name: "JSON", extensions: ["json"] }],
    });
    if (!path) return;
    try {
      const count = await api.exportData(path);
      notify("success", `已导出 ${count} 条记录`);
    } catch (e) {
      notify("error", String(e));
    }
  };

  const handleImport = async () => {
    const path = await openFileDialog({
      multiple: false,
      filters: [{ name: "JSON", extensions: ["json"] }],
    });
    if (typeof path !== "string") return;
    try {
      const added = await api.importData(path);
      notify("success", `导入完成，新增 ${added} 条记录`);
      refresh();
    } catch (e) {
      notify("error", String(e));
    }
  };

  // 数据未就绪时也立即渲染整体布局（侧边栏+顶栏），避免长时间空白等待
  if (!stats) {
    return (
      <div className="app">
        <Sidebar
          page={page}
          onPageChange={setPage}
          toolCount={tools.length}
          missingCount={0}
        />
        <div className="main">
          <header className="page-header">
            <div>
              <div className="page-title">{PAGE_META[page].title}</div>
              <div className="page-subtitle">{PAGE_META[page].subtitle}</div>
            </div>
          </header>
          <main
            className="content"
            style={{ display: "grid", placeItems: "center", gap: 12, color: "var(--text-3)" }}
          >
            <div className="spinner" />
            正在加载数据…
          </main>
        </div>
      </div>
    );
  }

  return (
    <div className="app">
      <Sidebar
        page={page}
        onPageChange={setPage}
        toolCount={tools.length}
        missingCount={stats.missingCount}
      />

      <div className="main">
        <header className="page-header">
          <div>
            <div className="page-title">{PAGE_META[page].title}</div>
            <div className="page-subtitle">{PAGE_META[page].subtitle}</div>
          </div>
          <div className="header-actions">
            <button className="btn btn-primary" onClick={openAdd}>
              <IconPlus size={16} /> 添加工具
            </button>
          </div>
        </header>

        <main className="content">
          {page === "dashboard" && (
            <Dashboard
              stats={stats}
              onLaunch={handleLaunch}
              onReveal={handleReveal}
              onAddClick={openAdd}
              onGoTools={() => setPage("tools")}
            />
          )}
          {page === "tools" && (
            <ToolsPage
              tools={tools}
              loading={loading}
              onRefresh={refresh}
              onLaunch={handleLaunch}
              onReveal={handleReveal}
              onEdit={openEdit}
              onDelete={setDeleteTarget}
              onToggleFavorite={handleToggleFavorite}
              onAddClick={openAdd}
            />
          )}
          {page === "stats" && <StatsPage stats={stats} tools={tools} />}
          {page === "settings" && (
            <SettingsPage
              dataPath={dataPath}
              toolCount={tools.length}
              onExport={handleExport}
              onImport={handleImport}
            />
          )}
        </main>
      </div>

      {formOpen && (
        <ToolFormModal
          key={editing ? editing.id : "new"}
          open
          initial={editing}
          categories={Array.from(new Set(tools.map((t) => t.category)))}
          onClose={() => setFormOpen(false)}
          onSubmit={handleSave}
        />
      )}

      {deleteTarget && (
        <ConfirmDialog
          open
          title="删除工具"
          message={`确定要删除「${deleteTarget.name}」吗？此操作只会移除记录，不会删除磁盘上的文件。`}
          confirmText="删除"
          onConfirm={confirmDelete}
          onClose={() => setDeleteTarget(null)}
        />
      )}

      <ToastStack
        items={toasts}
        onDismiss={(id) => setToasts((ts) => ts.filter((t) => t.id !== id))}
      />
    </div>
  );
}
