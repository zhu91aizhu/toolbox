import type { ToastItem } from "../types";
import { IconClose, IconInfo, IconWarning, IconZap } from "./icons";

interface ToastStackProps {
  items: ToastItem[];
  onDismiss: (id: number) => void;
}

export function ToastStack({ items, onDismiss }: ToastStackProps) {
  return (
    <div className="toast-stack">
      {items.map((t) => (
        <div key={t.id} className={`toast ${t.type}`}>
          {t.type === "success" ? (
            <IconZap size={17} />
          ) : t.type === "error" ? (
            <IconWarning size={17} />
          ) : (
            <IconInfo size={17} />
          )}
          <span>{t.text}</span>
          <button className="icon-btn" onClick={() => onDismiss(t.id)}>
            <IconClose size={14} />
          </button>
        </div>
      ))}
    </div>
  );
}
