import { IconClose, IconWarning } from "./icons";

interface ConfirmDialogProps {
  open: boolean;
  title: string;
  message: string;
  confirmText?: string;
  onConfirm: () => void;
  onClose: () => void;
}

export function ConfirmDialog({
  open,
  title,
  message,
  confirmText = "确认",
  onConfirm,
  onClose,
}: ConfirmDialogProps) {
  if (!open) return null;
  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal small" onClick={(e) => e.stopPropagation()}>
        <div className="modal-head">
          <div
            className="stat-icon warning"
            style={{ width: 38, height: 38, borderRadius: 10 }}
          >
            <IconWarning size={19} />
          </div>
          <div className="modal-title">{title}</div>
          <button className="icon-btn modal-close" onClick={onClose}>
            <IconClose size={16} />
          </button>
        </div>
        <div className="modal-body" style={{ color: "var(--text-2)", fontSize: 13 }}>
          {message}
        </div>
        <div className="modal-footer">
          <button className="btn btn-ghost" onClick={onClose}>
            取消
          </button>
          <button className="btn btn-danger" onClick={onConfirm}>
            {confirmText}
          </button>
        </div>
      </div>
    </div>
  );
}
