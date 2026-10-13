import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import type { PortableTool, ToolInput } from "../types";
import { ICON_PRESETS } from "../utils";
import { IconClose, IconFolder, IconShield, IconStar } from "./icons";

interface ToolFormModalProps {
  open: boolean;
  initial: PortableTool | null;
  categories: string[];
  onClose: () => void;
  onSubmit: (input: ToolInput) => Promise<void>;
}

interface FormState {
  name: string;
  exePath: string;
  icon: string;
  category: string;
  version: string;
  description: string;
  tagsText: string;
  favorite: boolean;
  runAsAdmin: boolean;
}

function buildForm(initial: PortableTool | null): FormState {
  return {
    name: initial?.name ?? "",
    exePath: initial?.exePath ?? "",
    icon: initial?.icon ?? "🧰",
    category: initial?.category ?? "",
    version: initial?.version ?? "",
    description: initial?.description ?? "",
    tagsText: initial?.tags.join(", ") ?? "",
    favorite: initial?.favorite ?? false,
    runAsAdmin: initial?.runAsAdmin ?? false,
  };
}

export function ToolFormModal({
  open: visible,
  initial,
  categories,
  onClose,
  onSubmit,
}: ToolFormModalProps) {
  const [form, setForm] = useState<FormState>(() => buildForm(initial));
  const [error, setError] = useState("");
  const [saving, setSaving] = useState(false);

  if (!visible) return null;

  const set = (patch: Partial<FormState>) => setForm((f) => ({ ...f, ...patch }));

  const pickExe = async () => {
    const selected = await open({
      multiple: false,
      filters: [{ name: "可执行文件", extensions: ["exe", "bat", "cmd", "com", "msc"] }],
    });
    if (typeof selected === "string") {
      const fileName = selected.split(/[\\/]/).pop() ?? "";
      const baseName = fileName.replace(/\.[^.]+$/, "");
      setForm((f) => ({
        ...f,
        exePath: selected,
        name: f.name.trim() ? f.name : baseName,
      }));
    }
  };

  const handleSubmit = async () => {
    if (!form.name.trim()) {
      setError("请填写工具名称");
      return;
    }
    if (!form.exePath.trim()) {
      setError("请选择可执行文件路径");
      return;
    }
    setError("");
    setSaving(true);
    try {
      await onSubmit({
        name: form.name,
        exePath: form.exePath,
        icon: form.icon,
        category: form.category,
        version: form.version,
        description: form.description,
        tags: form.tagsText
          .split(/[,，]/)
          .map((t) => t.trim())
          .filter(Boolean),
        favorite: form.favorite,
        runAsAdmin: form.runAsAdmin,
      });
      onClose();
    } catch (e) {
      setError(String(e));
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal" onClick={(e) => e.stopPropagation()}>
        <div className="modal-head">
          <div className="modal-title">{initial ? "编辑工具" : "添加便携软件"}</div>
          <button className="icon-btn modal-close" onClick={onClose}>
            <IconClose size={16} />
          </button>
        </div>

        <div className="modal-body">
          <div className="form-grid">
            {error && <div className="form-error">{error}</div>}

            <div className="form-field">
              <label className="form-label">
                工具名称<span className="req">*</span>
              </label>
              <input
                className="form-input"
                value={form.name}
                placeholder="如：7-Zip 便携版"
                onChange={(e) => set({ name: e.target.value })}
              />
            </div>

            <div className="form-field">
              <label className="form-label">分类</label>
              <input
                className="form-input"
                list="category-options"
                value={form.category}
                placeholder="如：压缩工具"
                onChange={(e) => set({ category: e.target.value })}
              />
              <datalist id="category-options">
                {categories.map((c) => (
                  <option key={c} value={c} />
                ))}
              </datalist>
            </div>

            <div className="form-field full">
              <label className="form-label">
                可执行文件路径<span className="req">*</span>
              </label>
              <div className="form-row-inline">
                <input
                  className="form-input"
                  value={form.exePath}
                  placeholder="D:\Portable\App\app.exe"
                  onChange={(e) => set({ exePath: e.target.value })}
                />
                <button className="btn btn-ghost" onClick={pickExe}>
                  <IconFolder size={15} /> 浏览
                </button>
              </div>
            </div>

            <div className="form-field">
              <label className="form-label">版本</label>
              <input
                className="form-input"
                value={form.version}
                placeholder="如：24.08"
                onChange={(e) => set({ version: e.target.value })}
              />
            </div>

            <div className="form-field">
              <label className="form-label">标签（逗号分隔）</label>
              <input
                className="form-input"
                value={form.tagsText}
                placeholder="压缩, 开源, 免费"
                onChange={(e) => set({ tagsText: e.target.value })}
              />
            </div>

            <div className="form-field full">
              <label className="form-label">图标</label>
              <div className="icon-picker">
                {ICON_PRESETS.map((emoji) => (
                  <button
                    key={emoji}
                    className={`icon-option${form.icon === emoji ? " active" : ""}`}
                    onClick={() => set({ icon: emoji })}
                  >
                    {emoji}
                  </button>
                ))}
                <input
                  className="form-input"
                  style={{ width: 90 }}
                  value={form.icon}
                  maxLength={4}
                  onChange={(e) => set({ icon: e.target.value })}
                />
              </div>
            </div>

            <div className="form-field full">
              <label className="form-label">描述</label>
              <textarea
                className="form-textarea"
                value={form.description}
                placeholder="这个工具的用途、特点……"
                onChange={(e) => set({ description: e.target.value })}
              />
            </div>

            <div className="form-field full">
              <label className="checkbox-row">
                <input
                  type="checkbox"
                  checked={form.favorite}
                  onChange={(e) => set({ favorite: e.target.checked })}
                />
                <IconStar size={15} /> 加入收藏
              </label>
            </div>

            <div className="form-field full">
              <label className="checkbox-row" title="启动该工具时弹出 UAC 提权提示">
                <input
                  type="checkbox"
                  checked={form.runAsAdmin}
                  onChange={(e) => set({ runAsAdmin: e.target.checked })}
                />
                <IconShield size={15} /> 以管理员身份运行（每次启动弹出 UAC 确认）
              </label>
            </div>
          </div>
        </div>

        <div className="modal-footer">
          <button className="btn btn-ghost" onClick={onClose}>
            取消
          </button>
          <button className="btn btn-primary" disabled={saving} onClick={handleSubmit}>
            {saving ? "保存中…" : initial ? "保存修改" : "添加工具"}
          </button>
        </div>
      </div>
    </div>
  );
}
