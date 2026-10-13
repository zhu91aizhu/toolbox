import { formatNumber } from "../utils";
import { IconDownload, IconInfo, IconUpload } from "../components/icons";

interface SettingsPageProps {
  dataPath: string;
  toolCount: number;
  onExport: () => void;
  onImport: () => void;
}

export function SettingsPage({ dataPath, toolCount, onExport, onImport }: SettingsPageProps) {
  return (
    <>
      <div className="panel" style={{ marginBottom: 16 }}>
        <div className="panel-title">
          <IconDownload size={17} /> 数据管理
          <span className="hint">全部数据保存在本机，不联网</span>
        </div>

        <div className="settings-row">
          <div className="info">
            <div className="name">导出数据</div>
            <div className="desc">将全部工具信息备份为 JSON 文件，便于迁移或存档。</div>
          </div>
          <button className="btn btn-ghost" onClick={onExport}>
            <IconDownload size={15} /> 导出 JSON
          </button>
        </div>

        <div className="settings-row">
          <div className="info">
            <div className="name">导入数据</div>
            <div className="desc">从备份文件恢复工具记录，相同 ID 的记录会自动跳过，不会覆盖现有数据。</div>
          </div>
          <button className="btn btn-ghost" onClick={onImport}>
            <IconUpload size={15} /> 导入 JSON
          </button>
        </div>
      </div>

      <div className="panel" style={{ marginBottom: 16 }}>
        <div className="panel-title">
          <IconInfo size={17} /> 数据文件
          <span className="hint">当前 {formatNumber(toolCount)} 条记录</span>
        </div>
        <div className="mono-path">{dataPath || "加载中…"}</div>
        <div className="desc" style={{ fontSize: 12, color: "var(--text-3)", marginTop: 10 }}>
          数据以 JSON 明文存储，可直接用文本编辑器查看或编辑（编辑后需重启应用生效）。
        </div>
      </div>

      <div className="panel">
        <div className="panel-title">
          <IconInfo size={17} /> 关于
        </div>
        <div className="settings-row">
          <div className="info">
            <div className="name">mzxtoolbox 便携工具箱</div>
            <div className="desc">版本 1.0.0 · Tauri 2 + React + Vite · 本地优先的便携软件管理器</div>
          </div>
        </div>
      </div>
    </>
  );
}
